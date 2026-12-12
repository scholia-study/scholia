import LockOutlined from "@mui/icons-material/LockOutlined";
import { Button, Paper, Tooltip } from "@mui/material";
import { Link } from "@tanstack/react-router";
import toast from "react-hot-toast";
import { useCreateJoinRequest } from "#/api/collegia/collegia";
import { FetchError } from "#/api/fetcher";
import type { CollegiumResponse } from "#/api/model";
import { OrnateFrame } from "#/components/OrnateFrame";
import { OrnateTag } from "#/components/OrnateTag";
import { MEMBER_TONE, STEWARD_TONE } from "../tones";
import { CollegiumSeal } from "./CollegiumSeal";

export function CollegiumCard({
    collegium,
    onJoinRequested,
}: {
    collegium: CollegiumResponse;
    /** Present on Discover rows — enables the ask-to-join action. */
    onJoinRequested?: () => void;
}) {
    const joinMutation = useCreateJoinRequest();

    const askToJoin = async (e: React.MouseEvent) => {
        // The whole card is a link — asking to join must not navigate.
        e.preventDefault();
        e.stopPropagation();
        try {
            await joinMutation.mutateAsync({ slug: collegium.slug });
            toast.success("Request sent — a collegium steward will review it.");
            onJoinRequested?.();
        } catch (err) {
            toast.error(
                err instanceof FetchError && err.message
                    ? err.message
                    : "Failed to send join request",
            );
        }
    };

    return (
        <Link
            to="/user/collegia/$slug"
            params={{ slug: collegium.slug }}
            className="block no-underline group"
        >
            <Paper
                square
                elevation={2}
                sx={{
                    position: "relative",
                    display: "flex",
                    alignItems: "center",
                    gap: 2.5,
                    px: 5,
                    py: 3,
                    transition: "box-shadow 0.15s",
                    "&:hover": {
                        boxShadow:
                            "3px 5px 10px -1px rgba(0,0,0,0.16), 2px 2px 3px 0 rgba(0,0,0,0.10)",
                    },
                }}
            >
                <OrnateFrame corner="laurel" />
                <CollegiumSeal name={collegium.name} />
                <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 mb-0.5">
                        <span className="text-lg font-semibold text-stone-900 truncate">
                            {collegium.name}
                        </span>
                        {collegium.is_private && (
                            <Tooltip title="Private collegium">
                                <LockOutlined
                                    sx={{
                                        fontSize: 14,
                                        color: "var(--color-stone-400)",
                                    }}
                                />
                            </Tooltip>
                        )}
                    </div>
                    {collegium.description && (
                        <p className="text-sm text-stone-500 truncate">
                            {collegium.description}
                        </p>
                    )}
                    <span className="text-sm tracking-wide text-stone-400 [font-variant-caps:all-small-caps]">
                        {collegium.member_count}{" "}
                        {collegium.member_count === 1 ? "member" : "members"}
                    </span>
                </div>
                {collegium.my_role === "steward" && (
                    <OrnateTag tone={STEWARD_TONE}>Steward</OrnateTag>
                )}
                {onJoinRequested && !collegium.my_role && (
                    <div className="shrink-0">
                        {collegium.my_pending_request ? (
                            <OrnateTag tone={MEMBER_TONE}>Requested</OrnateTag>
                        ) : (
                            <Button
                                size="small"
                                variant="outlined"
                                disabled={joinMutation.isPending}
                                onClick={askToJoin}
                                sx={{ textTransform: "none" }}
                            >
                                Ask to join
                            </Button>
                        )}
                    </div>
                )}
            </Paper>
        </Link>
    );
}
