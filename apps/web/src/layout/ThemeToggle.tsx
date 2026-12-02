import BrightnessAutoOutlined from "@mui/icons-material/BrightnessAutoOutlined";
import DarkModeOutlined from "@mui/icons-material/DarkModeOutlined";
import LightModeOutlined from "@mui/icons-material/LightModeOutlined";
import IconButton from "@mui/material/IconButton";
import { useColorScheme } from "@mui/material/styles";
import { useEffect } from "react";
import { LOC_STORAGE_KEYS } from "#/hooks/local-storage";

type Mode = "system" | "light" | "dark";

const NEXT: Record<Mode, Mode> = {
    system: "light",
    light: "dark",
    dark: "system",
};

const LABEL: Record<Mode, string> = {
    system: "Theme: system (click for light)",
    light: "Theme: light (click for dark)",
    dark: "Theme: dark (click for system)",
};

/**
 * MUI's `data-theme` only says light or dark, and `useColorScheme().mode` is
 * undefined until hydration. Mirroring the stored mode onto <html> before
 * paint lets the server-rendered toggle show the right icon from the start
 * (CSS picks it) instead of popping in once React mounts.
 */
export const THEME_MODE_INIT_SCRIPT = `(function () {
  try {
    document.documentElement.dataset.themeMode =
      localStorage.getItem(${JSON.stringify(LOC_STORAGE_KEYS.themeMode)}) || "system";
  } catch (e) {}
})();`;

const ICONS = [
    {
        mode: "system",
        Icon: BrightnessAutoOutlined,
        show: "in-data-[theme-mode=system]:flex",
    },
    {
        mode: "light",
        Icon: LightModeOutlined,
        show: "in-data-[theme-mode=light]:flex",
    },
    {
        mode: "dark",
        Icon: DarkModeOutlined,
        show: "in-data-[theme-mode=dark]:flex",
    },
] as const;

export function ThemeToggle() {
    const { mode, setMode } = useColorScheme();

    useEffect(() => {
        if (mode) document.documentElement.dataset.themeMode = mode;
    }, [mode]);

    const label = mode ? LABEL[mode] : "Toggle color theme";

    return (
        <IconButton
            size="small"
            onClick={() => mode && setMode(NEXT[mode])}
            title={label}
            aria-label={label}
        >
            {/* Wrapped: MUI's own display style would beat Tailwind's `hidden`. */}
            {ICONS.map(({ mode: m, Icon, show }) => (
                <span key={m} className={`hidden ${show}`}>
                    <Icon fontSize="small" />
                </span>
            ))}
        </IconButton>
    );
}
