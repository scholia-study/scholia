import { MenuItem, Switch, Tooltip } from "@mui/material";
import { Link } from "@tanstack/react-router";
import { useState } from "react";
import { useAuth } from "../../../hooks/useAuth";
import { useReaderPreferences } from "../context/ReaderPreferences";

const LABEL = "Show references in text";
const LOGIN_HINT = "Log in to see which passages have references";

/**
 * Switch for the underline beneath passages with references. Logged-out
 * readers see it greyed out; it stays focusable (`aria-disabled`, not
 * `disabled`) so hover, tap and keyboard all reach the reason why.
 */
export function ReferenceOverlayToggle({
    variant,
}: {
    variant: "menu" | "panel";
}) {
    const { showReferences, setShowReferences } = useReaderPreferences();
    const { isAuthenticated, isLoading } = useAuth();
    const [hintOpen, setHintOpen] = useState(false);

    const checked = isAuthenticated && showReferences;
    const locked = !isAuthenticated && !isLoading;
    const activate = () => {
        if (isAuthenticated) setShowReferences(!showReferences);
        else if (locked) setHintOpen(true);
    };

    const content = (
        <>
            <Switch
                size="small"
                checked={checked}
                disabled={!isAuthenticated}
                tabIndex={-1}
                aria-hidden
                sx={{ pointerEvents: "none" }}
            />
            <span className={isAuthenticated ? "" : "text-stone-400"}>
                {LABEL}
            </span>
        </>
    );
    const hint = locked && hintOpen && (
        <p className="m-0 px-3 py-1 text-xs whitespace-normal text-stone-500">
            <Link
                to="/login"
                className="text-stone-600 underline hover:text-stone-900"
            >
                Log in
            </Link>{" "}
            to see which passages have references.
        </p>
    );

    return (
        <>
            <Tooltip title={locked && !hintOpen ? LOGIN_HINT : ""}>
                {variant === "menu" ? (
                    <MenuItem
                        role="menuitemcheckbox"
                        aria-checked={checked}
                        aria-disabled={!isAuthenticated}
                        disableRipple
                        onClick={activate}
                        sx={{ py: 0.5, pl: 1.5, gap: 1 }}
                    >
                        {content}
                    </MenuItem>
                ) : (
                    <button
                        type="button"
                        role="switch"
                        aria-checked={checked}
                        aria-disabled={!isAuthenticated}
                        onClick={activate}
                        className={`flex w-full items-center gap-2 rounded px-2 py-1 text-left text-sm text-stone-700 transition-colors ${
                            isAuthenticated
                                ? "cursor-pointer hover:bg-stone-100"
                                : "cursor-default"
                        }`}
                    >
                        {content}
                    </button>
                )}
            </Tooltip>
            {hint}
        </>
    );
}
