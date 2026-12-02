import Fade from "@mui/material/Fade";
import { createTheme } from "@mui/material/styles";

// Global MUI theme.
// Tooltip:
//  - Use Fade instead of the default Grow. Grow's `transform: scale()` causes
//    a subpixel settle shift when the transition finishes; Fade is opacity-only.
//  - Disable Popper's GPU acceleration so it positions via integer top/left
//    instead of translate3d. See mui/material-ui#39064.
//
// Color scheme: MUI owns the light/dark/system mode (localStorage + the
// pre-paint init script in __root.tsx) and mirrors it to `data-theme` on
// <html>; styles.css keys Tailwind's dark palette off the same attribute.
// The dark palette's surfaces match the dark stone ramp in styles.css.
export const THEME_ATTRIBUTE = "[data-theme='%s']";

export const theme = createTheme({
    cssVariables: { colorSchemeSelector: THEME_ATTRIBUTE },
    colorSchemes: {
        light: true,
        dark: {
            palette: {
                background: { default: "#110f0d", paper: "#1a1816" },
                text: { primary: "#e7e4e1", secondary: "#898583" },
                divider: "#302d2b",
            },
        },
    },
    components: {
        MuiChip: {
            styleOverrides: {
                root: {
                    "& .MuiChip-label:empty": { paddingLeft: 0 },
                },
            },
        },
        MuiTooltip: {
            defaultProps: {
                slots: { transition: Fade },
                slotProps: {
                    popper: {
                        modifiers: [
                            {
                                name: "computeStyles",
                                options: { gpuAcceleration: false },
                            },
                        ],
                    },
                },
            },
        },
    },
});
