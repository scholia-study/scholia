// The WebGL half of the explorer. React owns the graph and the selection and
// tells the scene about them; the scene reports back what the pointer is on.
// Loaded on demand, so three.js never reaches pages without the explorer.

import {
    BufferAttribute,
    BufferGeometry,
    DoubleSide,
    Float32BufferAttribute,
    LineBasicMaterial,
    LineSegments,
    MathUtils,
    Mesh,
    PerspectiveCamera,
    Points,
    Scene,
    ShaderMaterial,
    Spherical,
    Vector2,
    Vector3,
    WebGLRenderer,
} from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { type ExplorerGraph, type ExplorerLink, nodeWeight } from "./graph";
import type { EraMark, ExplorerLayout } from "./layout";
import {
    RIBBON_FRAGMENT,
    RIBBON_VERTEX,
    STAR_FRAGMENT,
    STAR_VERTEX,
} from "./shaders";
import {
    buildRibbons,
    buildStars,
    linkCurve,
    mapCurve,
    type Ribbons,
    type Stars,
    starRadius,
} from "./shapes";

export type Target = { type: "node" | "link"; id: string };

export interface PointerTarget extends Target {
    x: number;
    y: number;
}

export interface SceneCallbacks {
    onHover: (target: PointerTarget | null) => void;
    onSelect: (target: Target | null) => void;
    onOpen: (nodeId: string) => void;
    onMapChange: (isMap: boolean) => void;
}

export interface EraLabel {
    element: HTMLElement;
    mark: EraMark;
}

const GROW_MS = 2600;
const REGROW_MS = 1200;
const IDLE_MS = 3000;
const CLICK_SLOP_PX = 4;
const LINK_REACH_PX = 9;
const FADE_MS = 250;
const LEAVE_MS = 600;
const ERA_LABEL_LEFT_PX = 16;
const MAP_MS = 1000;
const GLIDE_MS = 180;
// Angles from straight above. Entering sits below leaving, so the tree does
// not flicker between the two when held at the threshold.
const ENTER_MAP_ANGLE = 0.3;
const LEAVE_MAP_ANGLE = 0.45;
/** Not quite 0, where the direction the camera is turned would be lost. */
const OVERHEAD_ANGLE = 0.001;
const RING_STEPS = 128;
const HOME = new Vector3(5.2, 4.1, 8.8);
const HOME_ANGLE = 1.45;
const HOME_PULL_BACK = 1.4;
const FLY_MS = 250;
const FLY_NEAR = 3;
const FREE_MIN_DISTANCE = 0.5;
const FREE_MAX_DISTANCE = 40;
const FLY_ARRIVED = 0.002;

interface Flight {
    target: Vector3;
    distance: number;
}

/** A geometry whose vertices each belong to one node or link. */
interface Layer {
    geometry: BufferGeometry;
    owners: string[];
}

export class ExplorerScene {
    private readonly renderer: WebGLRenderer;
    private readonly scene = new Scene();
    private readonly camera = new PerspectiveCamera(36, 1, 0.1, 100);
    private readonly controls: OrbitControls;
    private readonly stars: Layer = {
        geometry: new BufferGeometry(),
        owners: [],
    };
    private readonly ribbons: Layer = {
        geometry: new BufferGeometry(),
        owners: [],
    };
    private readonly uniforms = {
        uGrow: { value: 0 },
        uMap: { value: 0 },
        uDim: { value: 0 },
        uLeave: { value: 0 },
        uLift: { value: 0 },
        uTime: { value: 0 },
        uPixelRatio: { value: 1 },
        uViewport: { value: new Vector2(1, 1) },
    };
    private readonly materials: ShaderMaterial[];
    private readonly rings = new LineSegments(
        new BufferGeometry(),
        new LineBasicMaterial({ transparent: true, depthTest: false }),
    );
    private readonly resizeObserver: ResizeObserver;
    private readonly reducedMotion = window.matchMedia(
        "(prefers-reduced-motion: reduce)",
    ).matches;

    private graph: ExplorerGraph | null = null;
    private layout: ExplorerLayout | null = null;
    private ownersDrawn = new Set<string>();
    private leaving = false;
    private linkSamples = new Map<
        string,
        { standing: Vector3; onMap: Vector3 }[]
    >();
    private selection: Target | null = null;
    private labels = new Map<string, HTMLElement>();
    private labelOrder: string[] = [];
    private eraLabels: EraLabel[] = [];

    private isMap = false;
    private isFree = false;
    private ribbonMesh: Mesh | null = null;
    private spinPaused = false;
    private linksShown = true;
    private flight: Flight | null = null;
    private mapProgress = 0;
    private orbiting = false;
    /** Set while the camera swings back down after the map is closed. */
    private descending = false;

    private width = 1;
    private height = 1;
    private dirty = true;
    private growMs = GROW_MS;
    private frameRequest = 0;
    private lastFrame = 0;
    private idleSince = performance.now();
    private pressed: { x: number; y: number } | null = null;

    constructor(
        private readonly host: HTMLElement,
        private readonly callbacks: SceneCallbacks,
    ) {
        this.renderer = new WebGLRenderer({ antialias: true, alpha: true });
        this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
        this.renderer.domElement.setAttribute("aria-hidden", "true");
        this.renderer.domElement.className = "absolute inset-0 cursor-grab";
        host.prepend(this.renderer.domElement);

        if (this.reducedMotion) this.uniforms.uGrow.value = 1;
        const material = (vertexShader: string, fragmentShader: string) =>
            new ShaderMaterial({
                uniforms: this.uniforms,
                vertexShader,
                fragmentShader,
                transparent: true,
                depthTest: false,
                depthWrite: false,
                side: DoubleSide,
            });
        const ribbonMaterial = material(RIBBON_VERTEX, RIBBON_FRAGMENT);
        const starMaterial = material(STAR_VERTEX, STAR_FRAGMENT);
        this.materials = [ribbonMaterial, starMaterial];
        const ribbonMesh = new Mesh(this.ribbons.geometry, ribbonMaterial);
        this.ribbonMesh = ribbonMesh;
        const starPoints = new Points(this.stars.geometry, starMaterial);
        ribbonMesh.renderOrder = 1;
        starPoints.renderOrder = 2;
        for (const object of [this.rings, ribbonMesh, starPoints]) {
            object.frustumCulled = false;
            this.scene.add(object);
        }

        this.controls = new OrbitControls(
            this.camera,
            this.renderer.domElement,
        );
        this.controls.enablePan = false;
        this.controls.enableDamping = !this.reducedMotion;
        this.controls.minDistance = 3;
        this.controls.maxDistance = 22;
        this.controls.minPolarAngle = OVERHEAD_ANGLE;
        this.controls.maxPolarAngle = 1.62;
        this.controls.autoRotateSpeed = 0.5;
        this.controls.addEventListener("change", this.invalidate);
        this.controls.addEventListener("start", this.holdStill);
        this.controls.addEventListener("end", this.release);

        const canvas = this.renderer.domElement;
        canvas.addEventListener("pointerdown", this.onPointerDown);
        canvas.addEventListener("pointermove", this.onPointerMove);
        canvas.addEventListener("pointerup", this.onPointerUp);
        canvas.addEventListener("pointerleave", this.onPointerLeave);
        canvas.addEventListener("dblclick", this.onDoubleClick);

        this.resizeObserver = new ResizeObserver(this.resize);
        this.resizeObserver.observe(host);
        this.resize();
        this.frameRequest = requestAnimationFrame(this.tick);
    }

    setGraph(graph: ExplorerGraph, layout: ExplorerLayout) {
        const first = this.graph === null;
        const previous =
            this.graph && this.layout && !this.reducedMotion
                ? { graph: this.graph, layout: this.layout }
                : null;
        this.graph = graph;
        this.layout = layout;

        const stars = buildStars(graph, layout, this.ownersDrawn);
        const ribbons = buildRibbons(graph, layout, this.ownersDrawn);
        this.ownersDrawn = new Set([...stars.owner, ...ribbons.owner]);
        this.leaving = previous
            ? appendDeparted(stars, ribbons, previous, graph)
            : false;
        this.uniforms.uLeave.value = this.leaving ? 0 : 1;
        fillLayer(this.stars, stars.owner, {
            position: [stars.position, 3],
            aMapPosition: [stars.mapPosition, 3],
            aColor: [stars.color, 3],
            aAlpha: [stars.alpha, 1],
            aDelay: [stars.delay, 1],
            aLeave: [stars.leave, 1],
            aSatellite: [stars.satellite, 1],
            aRadius: [stars.radius, 1],
            aRays: [stars.rays, 1],
        });
        fillLayer(this.ribbons, ribbons.owner, {
            position: [ribbons.position, 3],
            aMapPosition: [ribbons.mapPosition, 3],
            aMapTangent: [ribbons.mapTangent, 3],
            aColor: [ribbons.color, 3],
            aAlpha: [ribbons.alpha, 1],
            aDelay: [ribbons.delay, 1],
            aLeave: [ribbons.leave, 1],
            aSatellite: [ribbons.satellite, 1],
            aTangent: [ribbons.tangent, 3],
            aSide: [ribbons.side, 1],
            aWidth: [ribbons.width, 1],
            aAlong: [ribbons.along, 1],
        });
        this.ribbons.geometry.setIndex(ribbons.index);

        this.linkSamples = new Map(
            [...graph.links.values()].map((link) => [
                link.id,
                sampleLink(layout, link),
            ]),
        );
        this.rings.visible = this.uniforms.uMap.value > 0;
        this.rings.geometry.dispose();
        this.rings.geometry = ringGeometry(layout);
        this.labelOrder = [...graph.nodes.values()]
            .sort((a, b) => nodeWeight(b) - nodeWeight(a))
            .map((node) => node.id);

        if (!this.reducedMotion) {
            this.uniforms.uGrow.value = 0;
            this.growMs = first ? GROW_MS : REGROW_MS;
        }
        if (first) this.resetView();
        this.applySelection();
    }

    setSelection(selection: Target | null) {
        this.selection = selection;
        const focus = this.isFree && this.selectedNodeCentre();
        if (focus) this.flight = { target: focus, distance: FLY_NEAR };
        this.applySelection();
    }

    setMap(isMap: boolean) {
        if (isMap === this.isMap) return;
        this.isMap = isMap;
        this.descending = !isMap;
        const focus = this.isFree && this.selectedNodeCentre(isMap ? 1 : 0);
        if (focus) this.flight = { target: focus, distance: FLY_NEAR };
        this.restartIdle();
        this.dirty = true;
    }

    setLinksShown(shown: boolean) {
        if (this.ribbonMesh) this.ribbonMesh.visible = shown;
        this.linksShown = shown;
        this.dirty = true;
    }

    setSpinPaused(paused: boolean) {
        this.spinPaused = paused;
        this.dirty = true;
    }

    setFree(isFree: boolean) {
        if (isFree === this.isFree) return;
        this.isFree = isFree;
        this.controls.enablePan = isFree;
        this.controls.minDistance = isFree ? FREE_MIN_DISTANCE : 3;
        this.controls.maxDistance = isFree ? FREE_MAX_DISTANCE : 22;
        const focus = isFree && this.selectedNodeCentre();
        this.flight = focus
            ? { target: focus, distance: FLY_NEAR }
            : isFree
              ? null
              : this.homeFlight();
        this.restartIdle();
        this.dirty = true;
    }

    setDark(dark: boolean) {
        this.rings.material.color.set(dark ? "#ffffff" : "#44403c");
        this.uniforms.uLift.value = dark ? 0.5 : 0;
        this.dirty = true;
    }

    setLabels(labels: Map<string, HTMLElement>, eraLabels: EraLabel[]) {
        this.labels = labels;
        this.eraLabels = eraLabels;
        this.dirty = true;
    }

    /** Far enough out for the ring of external sources, wider on a narrow stage. */
    private pullBack(): number {
        return Math.max(
            HOME_PULL_BACK,
            (1.15 * HOME_PULL_BACK) / this.camera.aspect,
        );
    }

    resetView = () => {
        const middle = (this.layout?.height ?? 6) / 2;
        this.controls.target.set(0, middle, 0);
        // A narrow stage needs more distance to fit the tree's width.
        const pullBack = this.pullBack();
        const offset = new Spherical().setFromVector3(
            HOME.clone()
                .setY(HOME.y - middle)
                .multiplyScalar(pullBack),
        );
        if (this.isMap) offset.phi = OVERHEAD_ANGLE;
        this.camera.position.setFromSpherical(offset).add(this.controls.target);
        this.controls.update();
        this.dirty = true;
    };

    dispose() {
        cancelAnimationFrame(this.frameRequest);
        this.resizeObserver.disconnect();
        this.controls.dispose();
        this.stars.geometry.dispose();
        this.ribbons.geometry.dispose();
        for (const material of this.materials) material.dispose();
        this.rings.geometry.dispose();
        this.rings.material.dispose();
        this.renderer.dispose();
        this.renderer.domElement.remove();
    }

    /** The selection with everything it touches; null when nothing is. */
    private litIds(): Set<string> | null {
        const { graph, selection } = this;
        if (!graph || !selection) return null;
        const lit = new Set([selection.id]);
        for (const link of graph.links.values()) {
            const touches =
                selection.type === "link"
                    ? link.id === selection.id
                    : link.citingId === selection.id ||
                      link.citedId === selection.id;
            if (!touches) continue;
            lit.add(link.id);
            lit.add(link.citingId);
            lit.add(link.citedId);
        }
        return lit;
    }

    private applySelection() {
        const lit = this.litIds();
        for (const { geometry, owners } of [this.stars, this.ribbons]) {
            const mark = geometry.getAttribute("aMark");
            if (!lit || !mark) continue;
            owners.forEach((owner, i) => {
                const selected = owner === this.selection?.id;
                mark.setX(i, selected ? 2 : Number(lit.has(owner)));
            });
            mark.needsUpdate = true;
        }
        for (const [id, element] of this.labels) {
            element.dataset.faded = String(!!lit && !lit.has(id));
        }
        this.dirty = true;
    }

    private selectedNodeCentre(flatness?: number): Vector3 | null {
        return this.selection?.type === "node"
            ? this.centreOf(this.selection.id, flatness)
            : null;
    }

    private homeFlight(): Flight {
        const middle = (this.layout?.height ?? 6) / 2;
        const pullBack = this.pullBack();
        return {
            target: new Vector3(0, middle, 0),
            distance:
                HOME.clone()
                    .setY(HOME.y - middle)
                    .length() * pullBack,
        };
    }

    /** Slides the orbit centre and distance toward the flight's goal. */
    private fly(elapsed: number) {
        const { flight } = this;
        if (!flight) return;
        const offset = this.camera.position.clone().sub(this.controls.target);
        const distance = offset.length();
        const remaining = flight.target.clone().sub(this.controls.target);
        const distanceLeft = flight.distance - distance;
        if (
            remaining.length() < FLY_ARRIVED &&
            Math.abs(distanceLeft) < FLY_ARRIVED
        ) {
            this.flight = null;
            return;
        }
        const share = this.reducedMotion ? 1 : 1 - Math.exp(-elapsed / FLY_MS);
        this.controls.target.addScaledVector(remaining, share);
        offset.setLength(distance + distanceLeft * share);
        this.camera.position.copy(this.controls.target).add(offset);
        this.dirty = true;
    }

    private invalidate = () => {
        this.dirty = true;
    };

    private holdStill = () => {
        this.idleSince = Number.POSITIVE_INFINITY;
        this.orbiting = true;
        this.descending = false;
        this.flight = null;
    };

    private release = () => {
        this.orbiting = false;
        this.restartIdle();
    };

    private restartIdle = () => {
        this.idleSince = performance.now();
    };

    /** Turns to and from the map as the camera nears the top or leaves it. */
    private followCamera() {
        // Until the first graph arrives the camera has not been placed.
        if (!this.graph) return;
        const angle = this.controls.getPolarAngle();
        const enter =
            !this.isMap && !this.descending && angle < ENTER_MAP_ANGLE;
        const leave = this.isMap && this.orbiting && angle > LEAVE_MAP_ANGLE;
        if (!enter && !leave) return;
        this.isMap = enter;
        const focus = this.isFree && this.selectedNodeCentre(enter ? 1 : 0);
        if (focus) this.flight = { target: focus, distance: FLY_NEAR };
        this.callbacks.onMapChange(enter);
    }

    /** Squares the camera up over the map, or swings it back to the side. */
    private glide(elapsed: number) {
        if (this.orbiting || (!this.isMap && !this.descending)) return;
        const goal = this.isMap ? OVERHEAD_ANGLE : HOME_ANGLE;
        const offset = new Spherical().setFromVector3(
            this.camera.position.clone().sub(this.controls.target),
        );
        const remaining = goal - offset.phi;
        if (Math.abs(remaining) < 0.002) {
            this.descending = false;
            return;
        }
        offset.phi += this.reducedMotion
            ? remaining
            : remaining * (1 - Math.exp(-elapsed / GLIDE_MS));
        this.camera.position.setFromSpherical(offset).add(this.controls.target);
    }

    private fadeDeparted(elapsed: number) {
        if (!this.leaving || !this.graph || !this.layout) return;
        const leave = this.uniforms.uLeave;
        leave.value = Math.min(1, leave.value + elapsed / LEAVE_MS);
        this.dirty = true;
        if (leave.value < 1) return;
        this.setGraph(this.graph, this.layout);
    }

    private morph(elapsed: number) {
        const goal = this.isMap ? 1 : 0;
        if (this.mapProgress === goal) return;
        const step = this.reducedMotion ? 1 : elapsed / MAP_MS;
        this.mapProgress = this.isMap
            ? Math.min(1, this.mapProgress + step)
            : Math.max(0, this.mapProgress - step);
        const eased = MathUtils.smootherstep(this.mapProgress, 0, 1);
        this.uniforms.uMap.value = eased;
        this.rings.material.opacity = 0.22 * eased;
        this.rings.visible = eased > 0;
        this.dirty = true;
    }

    private resize = () => {
        const { width, height } = this.host.getBoundingClientRect();
        if (!width || !height) return;
        this.width = width;
        this.height = height;
        this.renderer.setSize(width, height);
        this.camera.aspect = width / height;
        this.camera.updateProjectionMatrix();
        const pixelRatio = this.renderer.getPixelRatio();
        this.uniforms.uPixelRatio.value = pixelRatio;
        this.uniforms.uViewport.value.set(
            width * pixelRatio,
            height * pixelRatio,
        );
        this.dirty = true;
    };

    private tick = (now: number) => {
        this.frameRequest = requestAnimationFrame(this.tick);
        const elapsed = Math.min(now - (this.lastFrame || now), 100);
        this.lastFrame = now;

        const grow = this.uniforms.uGrow;
        if (this.graph && grow.value < 1) {
            grow.value = Math.min(1, grow.value + elapsed / this.growMs);
            this.dirty = true;
        }
        const dim = this.uniforms.uDim;
        const dimTarget = this.selection ? 1 : 0;
        if (dim.value !== dimTarget) {
            const step = this.reducedMotion ? 1 : elapsed / FADE_MS;
            dim.value = this.selection
                ? Math.min(1, dim.value + step)
                : Math.max(0, dim.value - step);
            this.dirty = true;
        }
        this.controls.autoRotate =
            !this.reducedMotion &&
            !this.spinPaused &&
            !this.selection &&
            !this.isMap &&
            !this.isFree &&
            !this.descending &&
            now - this.idleSince > IDLE_MS;
        this.fadeDeparted(elapsed);
        this.glide(elapsed);
        this.fly(elapsed);
        this.controls.update(elapsed / 1000);
        this.followCamera();
        this.morph(elapsed);
        if (
            !this.reducedMotion &&
            (this.selection || this.controls.autoRotate)
        ) {
            this.uniforms.uTime.value += elapsed / 1000;
            this.dirty = true;
        }

        if (this.dirty) {
            this.dirty = false;
            this.renderer.render(this.scene, this.camera);
            this.placeLabels();
        }
    };

    private toScreen(point: Vector3): { x: number; y: number; z: number } {
        const projected = point.clone().project(this.camera);
        return {
            x: ((projected.x + 1) / 2) * this.width,
            y: ((1 - projected.y) / 2) * this.height,
            z: projected.z,
        };
    }

    private centreOf(
        id: string,
        flatness = this.uniforms.uMap.value,
    ): Vector3 | null {
        const standing = this.layout?.positions.get(id);
        const onMap = this.layout?.mapPositions.get(id);
        if (!standing || !onMap) return null;
        return new Vector3(...standing).lerp(new Vector3(...onMap), flatness);
    }

    private pixelsPerUnit(at: Vector3): number {
        const depth = -at.clone().applyMatrix4(this.camera.matrixWorldInverse)
            .z;
        return (
            this.height /
            (2 * Math.tan(MathUtils.degToRad(this.camera.fov / 2)) * depth)
        );
    }

    private placeLabels() {
        const { graph } = this;
        if (!graph) return;
        const taken: DOMRect[] = [];
        const lit = this.litIds();
        const order = lit
            ? [...this.labelOrder].sort(
                  (a, b) =>
                      Number(b === this.selection?.id) -
                          Number(a === this.selection?.id) ||
                      Number(lit.has(b)) - Number(lit.has(a)),
              )
            : this.labelOrder;
        for (const id of order) {
            const element = this.labels.get(id);
            const node = graph.nodes.get(id);
            const centre = this.centreOf(id);
            if (!element || !node || !centre) continue;
            const { x, y: starY, z } = this.toScreen(centre);
            const y = starY - starRadius(node) * this.pixelsPerUnit(centre);
            const box = new DOMRect(
                x - element.offsetWidth / 2,
                y - element.offsetHeight,
                element.offsetWidth,
                element.offsetHeight,
            );
            const crowded = taken.some(
                (other) =>
                    box.left < other.right &&
                    box.right > other.left &&
                    box.top < other.bottom &&
                    box.bottom > other.top,
            );
            const hidden = node.external && !lit?.has(id);
            const shown =
                z < 1 && !hidden && (!crowded || id === this.selection?.id);
            element.style.transform = `translate(${Math.round(box.x)}px, ${Math.round(box.y)}px)`;
            element.style.visibility = shown ? "visible" : "hidden";
            if (shown) taken.push(box);
        }

        // Down the left side of the tree, or on the foot of each map ring.
        const flat = this.uniforms.uMap.value;
        const screenDown = new Vector3()
            .setFromMatrixColumn(this.camera.matrixWorld, 1)
            .negate();
        for (const { element, mark } of this.eraLabels) {
            const beside = this.toScreen(new Vector3(0, mark.y, 0));
            const onRing = this.toScreen(
                new Vector3(0, this.layout?.height ?? 0, 0)
                    .multiplyScalar(0.5)
                    .addScaledVector(screenDown, mark.mapRadius),
            );
            const x = MathUtils.lerp(
                ERA_LABEL_LEFT_PX,
                onRing.x - element.offsetWidth / 2,
                flat,
            );
            const y =
                MathUtils.lerp(beside.y, onRing.y, flat) -
                element.offsetHeight / 2;
            element.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
            element.style.visibility = beside.z < 1 ? "visible" : "hidden";
        }
    }

    private pick(x: number, y: number): Target | null {
        const { graph } = this;
        if (!graph) return null;

        let node: { id: string; distance: number } | null = null;
        const lit = this.litIds();
        for (const candidate of graph.nodes.values()) {
            if (candidate.external && !lit?.has(candidate.id)) continue;
            const centre = this.centreOf(candidate.id);
            if (!centre) continue;
            const at = this.toScreen(centre);
            const scale = this.pixelsPerUnit(centre);
            const reach = Math.max(10, starRadius(candidate) * 0.6 * scale);
            const distance = Math.hypot(at.x - x, at.y - y) / reach;
            if (distance < (node?.distance ?? 1)) {
                node = { id: candidate.id, distance };
            }
        }
        if (node) return { type: "node", id: node.id };

        let link: { id: string; distance: number } | null = null;
        if (!this.linksShown) return null;
        for (const [id, samples] of this.linkSamples) {
            const ends = graph.links.get(id);
            const external =
                graph.nodes.get(ends?.citingId ?? "")?.external ||
                graph.nodes.get(ends?.citedId ?? "")?.external;
            if (external && !lit?.has(id)) continue;
            const [first, ...rest] = samples.map(({ standing, onMap }) =>
                this.toScreen(
                    standing.clone().lerp(onMap, this.uniforms.uMap.value),
                ),
            );
            let previous = first;
            for (const next of rest) {
                const distance = distanceToSegment(x, y, previous, next);
                if (distance < (link?.distance ?? LINK_REACH_PX)) {
                    link = { id, distance };
                }
                previous = next;
            }
        }
        return link && { type: "link", id: link.id };
    }

    private pointerAt(event: MouseEvent): { x: number; y: number } {
        const rect = this.renderer.domElement.getBoundingClientRect();
        return { x: event.clientX - rect.left, y: event.clientY - rect.top };
    }

    private onPointerDown = (event: PointerEvent) => {
        this.pressed = this.pointerAt(event);
        this.callbacks.onHover(null);
    };

    private onPointerMove = (event: PointerEvent) => {
        if (this.pressed || event.pointerType === "touch") return;
        const at = this.pointerAt(event);
        const target = this.pick(at.x, at.y);
        this.renderer.domElement.style.cursor = target ? "pointer" : "";
        if (target) this.restartIdle();
        this.callbacks.onHover(target && { ...target, ...at });
    };

    private onPointerUp = (event: PointerEvent) => {
        const { pressed } = this;
        this.pressed = null;
        if (!pressed) return;
        const { x, y } = this.pointerAt(event);
        if (Math.hypot(x - pressed.x, y - pressed.y) > CLICK_SLOP_PX) return;
        this.callbacks.onSelect(this.pick(x, y));
    };

    private onPointerLeave = () => {
        this.callbacks.onHover(null);
    };

    private onDoubleClick = (event: MouseEvent) => {
        const { x, y } = this.pointerAt(event);
        const target = this.pick(x, y);
        if (target?.type === "node") this.callbacks.onOpen(target.id);
        else if (!target) this.resetView();
    };
}

function sampleLink(layout: ExplorerLayout, link: ExplorerLink) {
    const onMap = mapCurve(layout, link).getPoints(20);
    return linkCurve(layout, link)
        .getPoints(20)
        .map((standing, i) => ({ standing, onMap: onMap[i] }));
}

function ringGeometry(layout: ExplorerLayout): BufferGeometry {
    const points: Vector3[] = [];
    for (const { mapRadius } of layout.eras) {
        const at = (step: number) => {
            const angle = (step / RING_STEPS) * 2 * Math.PI;
            return new Vector3(
                Math.cos(angle) * mapRadius,
                layout.height / 2,
                Math.sin(angle) * mapRadius,
            );
        };
        for (let i = 0; i < RING_STEPS; i++) points.push(at(i), at(i + 1));
    }
    return new BufferGeometry().setFromPoints(points);
}

/**
 * Keeps what the new graph dropped on screen, marked to fade, until the fade
 * has run and the layers are rebuilt without it.
 */
function appendDeparted(
    stars: Stars,
    ribbons: Ribbons,
    previous: { graph: ExplorerGraph; layout: ExplorerLayout },
    graph: ExplorerGraph,
): boolean {
    const everDrawn = new Set([
        ...previous.graph.nodes.keys(),
        ...previous.graph.links.keys(),
    ]);
    const goneNodes = new Map(
        [...previous.graph.nodes].filter(([id]) => !graph.nodes.has(id)),
    );
    const goneLinks = new Map(
        [...previous.graph.links].filter(([id]) => !graph.links.has(id)),
    );
    if (goneNodes.size === 0 && goneLinks.size === 0) return false;
    const goneStars = buildStars(
        { nodes: goneNodes, links: new Map() },
        previous.layout,
        everDrawn,
    );
    const goneRibbons = buildRibbons(
        { nodes: previous.graph.nodes, links: goneLinks },
        previous.layout,
        everDrawn,
    );
    goneStars.leave.fill(1);
    goneRibbons.leave.fill(1);
    const offset = ribbons.owner.length;
    for (const key of Object.keys(goneStars) as (keyof Stars)[]) {
        (stars[key] as unknown[]).push(...goneStars[key]);
    }
    for (const key of Object.keys(goneRibbons) as (keyof Ribbons)[]) {
        const values =
            key === "index"
                ? goneRibbons.index.map((i) => i + offset)
                : goneRibbons[key];
        (ribbons[key] as unknown[]).push(...values);
    }
    return true;
}

function fillLayer(
    layer: Layer,
    owners: string[],
    attributes: Record<string, [values: number[], itemSize: number]>,
) {
    layer.owners = owners;
    // A buffer cannot change length once drawn, so drop the old ones first.
    layer.geometry.dispose();
    for (const [name, [values, itemSize]] of Object.entries(attributes)) {
        layer.geometry.setAttribute(
            name,
            new Float32BufferAttribute(values, itemSize),
        );
    }
    layer.geometry.setAttribute(
        "aMark",
        new BufferAttribute(new Float32Array(owners.length), 1),
    );
}

function distanceToSegment(
    x: number,
    y: number,
    a: { x: number; y: number },
    b: { x: number; y: number },
): number {
    const dx = b.x - a.x;
    const dy = b.y - a.y;
    const along = ((x - a.x) * dx + (y - a.y) * dy) / (dx * dx + dy * dy || 1);
    const t = Math.min(1, Math.max(0, along));
    return Math.hypot(a.x + t * dx - x, a.y + t * dy - y);
}
