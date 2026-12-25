import CloseOutlined from "@mui/icons-material/CloseOutlined";
import SearchOutlined from "@mui/icons-material/SearchOutlined";
import { type ReactNode, type RefObject, useRef, useState } from "react";
import { StarMark } from "../../../components/StarMark";
import {
    type Era,
    GENRE_RAMPS,
    SCRIPTURE_ACCENT,
    type WorkGenre,
} from "../../../genre";
import {
    ERA_LABELS,
    GENRE_LABELS,
    isFiltering,
    type LibraryFilter,
    NO_FILTER,
} from "../filter";

function toggled<T>(set: ReadonlySet<T>, value: T): Set<T> {
    const next = new Set(set);
    if (!next.delete(value)) next.add(value);
    return next;
}

function genreColor(genre: WorkGenre): string {
    return genre === "scripture"
        ? SCRIPTURE_ACCENT
        : GENRE_RAMPS[genre].earlyModern;
}

/**
 * A single Filter button until it is opened. Whatever is chosen stays beside
 * the button, each choice a chip that removes itself. The panel floats over
 * the room above the shelf rather than pushing it down. Pointing at the
 * button opens it for as long as the pointer stays; a click, or focus inside
 * it, keeps it open until dismissed.
 */
export function LibraryFilterBar({
    filter,
    onChange,
    genres,
    eras,
    shown,
    total,
}: {
    filter: LibraryFilter;
    onChange: (filter: LibraryFilter) => void;
    genres: WorkGenre[];
    eras: Era[];
    shown: number;
    total: number;
}) {
    const [isHovered, setIsHovered] = useState(false);
    const [isPinned, setIsPinned] = useState(false);
    const isOpen = isHovered || isPinned;
    const inputRef = useRef<HTMLInputElement>(null);
    const close = () => {
        setIsPinned(false);
        setIsHovered(false);
        inputRef.current?.blur();
    };
    const active = isFiltering(filter);
    const query = filter.query.trim();
    const toggleGenre = (genre: WorkGenre) =>
        onChange({ ...filter, genres: toggled(filter.genres, genre) });
    const toggleEra = (era: Era) =>
        onChange({ ...filter, eras: toggled(filter.eras, era) });

    return (
        <div
            className="relative mb-8"
            onMouseLeave={() => setIsHovered(false)}
            onBlur={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget)) {
                    setIsPinned(false);
                }
            }}
        >
            <div className="flex flex-wrap items-center justify-center gap-1.5">
                <button
                    type="button"
                    aria-expanded={isOpen}
                    onMouseEnter={() => setIsHovered(true)}
                    onClick={() => {
                        if (isPinned) close();
                        else {
                            setIsPinned(true);
                            inputRef.current?.focus();
                        }
                    }}
                    className="group mr-1 flex cursor-pointer items-center gap-2 py-1 text-stone-500 transition-colors duration-300 hover:text-stone-900 aria-expanded:text-stone-900"
                >
                    <Flourish side="left" />
                    <SearchOutlined sx={{ fontSize: 15 }} />
                    <span className="text-xs tracking-[0.25em] uppercase">
                        Filter
                    </span>
                    <Flourish side="right" />
                </button>
                {query && (
                    <Chip
                        pressed
                        onClick={() => onChange({ ...filter, query: "" })}
                    >
                        “{query}”
                        <CloseOutlined sx={{ fontSize: 12 }} />
                    </Chip>
                )}
                {genres
                    .filter((genre) => filter.genres.has(genre))
                    .map((genre) => (
                        <Chip
                            key={genre}
                            pressed
                            onClick={() => toggleGenre(genre)}
                        >
                            <GenreStar genre={genre} />
                            {GENRE_LABELS[genre]}
                            <CloseOutlined sx={{ fontSize: 12 }} />
                        </Chip>
                    ))}
                {eras
                    .filter((era) => filter.eras.has(era))
                    .map((era) => (
                        <Chip key={era} pressed onClick={() => toggleEra(era)}>
                            {ERA_LABELS[era]}
                            <CloseOutlined sx={{ fontSize: 12 }} />
                        </Chip>
                    ))}
                {active && (
                    <span className="ml-2 flex items-center gap-3 text-xs text-stone-400">
                        {shown} of {total} works
                        <button
                            type="button"
                            onClick={() => onChange(NO_FILTER)}
                            className="cursor-pointer text-stone-500 hover:text-stone-900 hover:underline"
                        >
                            Clear
                        </button>
                    </span>
                )}
            </div>
            <div
                inert={!isOpen}
                onFocus={() => setIsPinned(true)}
                className={`absolute inset-x-0 top-full z-40 pt-2 transition-[opacity,translate] duration-200 ease-out motion-reduce:transition-none ${
                    isOpen
                        ? "translate-y-0 opacity-100"
                        : "pointer-events-none -translate-y-1 opacity-0"
                }`}
            >
                <div className="bg-white p-4">
                    <LibraryFilterFields
                        filter={filter}
                        onChange={onChange}
                        genres={genres}
                        eras={eras}
                        isCentred
                        inputRef={inputRef}
                        onDone={close}
                    />
                </div>
            </div>
        </div>
    );
}

/** The search field, genres and eras, wherever they are shown. */
export function LibraryFilterFields({
    filter,
    onChange,
    genres,
    eras,
    isCentred = false,
    inputRef,
    onDone,
}: {
    filter: LibraryFilter;
    onChange: (filter: LibraryFilter) => void;
    genres: WorkGenre[];
    eras: Era[];
    isCentred?: boolean;
    inputRef?: RefObject<HTMLInputElement | null>;
    /** Enter or Escape in the search field. */
    onDone?: () => void;
}) {
    const row = `flex flex-wrap items-center gap-1.5 ${isCentred ? "justify-center" : ""}`;
    return (
        <div className="space-y-3">
            <label
                className={`flex items-center gap-2 border-b border-stone-300 pb-1.5 text-stone-500 focus-within:border-stone-700 ${isCentred ? "mx-auto w-1/2" : ""}`}
            >
                <SearchOutlined sx={{ fontSize: 18 }} />
                <input
                    type="search"
                    ref={inputRef}
                    value={filter.query}
                    onChange={(e) =>
                        onChange({ ...filter, query: e.target.value })
                    }
                    onKeyDown={(e) => {
                        if (e.key === "Escape" || e.key === "Enter") onDone?.();
                    }}
                    placeholder="Search works and authors"
                    aria-label="Search works and authors"
                    className="min-w-0 flex-1 bg-transparent text-sm text-stone-900 outline-none placeholder:text-stone-400 [&::-webkit-search-cancel-button]:hidden"
                />
            </label>
            <div className={row}>
                {genres.map((genre) => (
                    <Chip
                        key={genre}
                        pressed={filter.genres.has(genre)}
                        onClick={() =>
                            onChange({
                                ...filter,
                                genres: toggled(filter.genres, genre),
                            })
                        }
                    >
                        <GenreStar genre={genre} />
                        {GENRE_LABELS[genre]}
                    </Chip>
                ))}
            </div>
            <div className={row}>
                {eras.map((era) => (
                    <Chip
                        key={era}
                        pressed={filter.eras.has(era)}
                        onClick={() =>
                            onChange({
                                ...filter,
                                eras: toggled(filter.eras, era),
                            })
                        }
                    >
                        {ERA_LABELS[era]}
                    </Chip>
                ))}
            </div>
        </div>
    );
}

/**
 * A lozenge trailing a tapering hairline, as on an engraved title page. It
 * draws out and takes the colour of the shelf's oak while the panel is near.
 */
function Flourish({ side }: { side: "left" | "right" }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 40 8"
            className={`h-2 w-8 text-stone-400 transition-[width,color] duration-300 ease-out group-hover:w-12 group-hover:text-[#8f5d2c] group-aria-expanded:w-12 group-aria-expanded:text-[#8f5d2c] motion-reduce:transition-none ${
                side === "left" ? "-scale-x-100" : ""
            }`}
            preserveAspectRatio="none"
        >
            <path d="M1 4 L5 1 L9 4 L5 7 Z" fill="currentColor" />
            <path d="M9 3.3 L40 4 L9 4.7 Z" fill="currentColor" />
        </svg>
    );
}

function GenreStar({ genre }: { genre: WorkGenre }) {
    return (
        <StarMark
            genre={genre}
            color={genreColor(genre)}
            className="size-3 group-aria-pressed:brightness-[3]"
        />
    );
}

function Chip({
    pressed,
    onClick,
    children,
}: {
    pressed: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            aria-pressed={pressed}
            onClick={onClick}
            className="group flex cursor-pointer items-center gap-1.5 rounded-full border border-stone-300 px-2.5 py-0.5 text-xs text-stone-600 transition-colors hover:border-stone-500 hover:text-stone-900 aria-pressed:border-stone-800 aria-pressed:bg-stone-800 aria-pressed:text-white"
        >
            {children}
        </button>
    );
}
