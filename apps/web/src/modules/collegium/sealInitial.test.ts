import { describe, expect, it } from "vitest";
import { sealInitial } from "./sealInitial";

describe("sealInitial", () => {
    it.each([
        ["Hogwarts", "H"],
        ["The Round Table", "R"],
        ["  the   Lyceum ", "L"],
        ["Der Wiener Kreis", "W"],
        ["L' Académie", "A"],
        ["ἡ Ἀκαδημία", "Ἀ"],
        ["The", "T"],
        ["éclat", "É"],
        ["", ""],
    ])("%j → %j", (name, initial) => {
        expect(sealInitial(name)).toBe(initial);
    });
});
