import { STAR_RAYS, type WorkGenre } from "../genre";

/** The flat form of the star a work has in the reference galaxy. */
export function StarMark({
    genre,
    className,
    color,
}: {
    genre: WorkGenre;
    className: string;
    color: string;
}) {
    const rays = STAR_RAYS[genre];
    const points = Array.from({ length: rays * 2 }, (_, i) => {
        const radius = i % 2 === 0 ? 10 : 3.5;
        const angle = (i * Math.PI) / rays;
        const x = Math.sin(angle) * radius;
        const y = -Math.cos(angle) * radius;
        return `${x.toFixed(2)},${y.toFixed(2)}`;
    });
    return (
        <svg aria-hidden="true" viewBox="-10 -10 20 20" className={className}>
            <polygon points={points.join(" ")} fill={color} />
        </svg>
    );
}
