// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ReferenceOverlayToggle } from "./components/ReferenceOverlayToggle";

const state = vi.hoisted(() => ({
    auth: { isAuthenticated: false, isLoading: false },
    showReferences: false,
    setShowReferences: vi.fn(),
}));
vi.mock("../../hooks/useAuth", () => ({ useAuth: () => state.auth }));
vi.mock("./context/ReaderPreferences", () => ({
    useReaderPreferences: () => state,
}));
vi.mock("@tanstack/react-router", () => ({
    Link: ({ to, children }: { to: string; children: ReactNode }) => (
        <a href={to}>{children}</a>
    ),
}));

describe("ReferenceOverlayToggle", () => {
    beforeEach(() => {
        state.auth = { isAuthenticated: false, isLoading: false };
        state.showReferences = false;
        state.setShowReferences.mockReset();
    });
    afterEach(cleanup);

    it("flips the preference for a logged-in reader", () => {
        state.auth = { isAuthenticated: true, isLoading: false };
        render(<ReferenceOverlayToggle variant="panel" />);
        const toggle = screen.getByRole("switch");
        expect(toggle.getAttribute("aria-checked")).toBe("false");
        fireEvent.click(toggle);
        expect(state.setShowReferences).toHaveBeenCalledWith(true);
    });

    it("explains itself instead of switching when logged out", () => {
        state.showReferences = true;
        render(<ReferenceOverlayToggle variant="panel" />);
        const toggle = screen.getByRole("switch");
        expect(toggle.getAttribute("aria-disabled")).toBe("true");
        expect(toggle.getAttribute("aria-checked")).toBe("false");
        expect(toggle.hasAttribute("disabled")).toBe(false);
        expect(screen.queryByRole("link")).toBeNull();
        fireEvent.click(toggle);
        expect(state.setShowReferences).not.toHaveBeenCalled();
        expect(screen.getByRole("link").getAttribute("href")).toBe("/login");
    });

    it("gives no login hint while the session is still loading", () => {
        state.auth = { isAuthenticated: false, isLoading: true };
        render(<ReferenceOverlayToggle variant="panel" />);
        fireEvent.click(screen.getByRole("switch"));
        expect(screen.queryByRole("link")).toBeNull();
    });
});
