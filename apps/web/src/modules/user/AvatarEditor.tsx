import PhotoCameraOutlined from "@mui/icons-material/PhotoCameraOutlined";
import Avatar from "@mui/material/Avatar";
import CircularProgress from "@mui/material/CircularProgress";
import Menu from "@mui/material/Menu";
import MenuItem from "@mui/material/MenuItem";
import { useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import toast from "react-hot-toast";
import {
    getGetProfileQueryKey,
    getMeQueryKey,
    useRemoveAvatar,
    useUploadAvatar,
} from "#/api/auth/auth";
import { FetchError } from "#/api/fetcher";

const ACCEPTED_TYPES = ["image/jpeg", "image/png", "image/webp"];
const MAX_UPLOAD_BYTES = 5 * 1024 * 1024;

/** The profile avatar, with a hover overlay to upload or remove it. */
export function AvatarEditor({
    avatarUrl,
    displayName,
}: {
    avatarUrl: string | null | undefined;
    displayName: string;
}) {
    const queryClient = useQueryClient();
    const fileInput = useRef<HTMLInputElement>(null);
    const [menuAnchor, setMenuAnchor] = useState<HTMLElement | null>(null);
    const upload = useUploadAvatar();
    const remove = useRemoveAvatar();
    const busy = upload.isPending || remove.isPending;

    const refresh = () => {
        queryClient.invalidateQueries({ queryKey: getGetProfileQueryKey() });
        queryClient.invalidateQueries({ queryKey: getMeQueryKey() });
    };

    const fail = (err: unknown) =>
        toast.error(
            err instanceof FetchError ? err.message : "Something went wrong.",
        );

    const onFileChosen = async (file: File | undefined) => {
        if (!file) return;
        if (!ACCEPTED_TYPES.includes(file.type)) {
            toast.error("Choose a JPEG, PNG, or WebP image.");
            return;
        }
        if (file.size > MAX_UPLOAD_BYTES) {
            toast.error("Image exceeds the 5 MB upload limit.");
            return;
        }
        try {
            await upload.mutateAsync({ data: { file } });
            toast.success("Avatar updated.");
            refresh();
        } catch (err) {
            fail(err);
        }
    };

    const onRemove = async () => {
        setMenuAnchor(null);
        try {
            await remove.mutateAsync();
            toast.success("Avatar removed.");
            refresh();
        } catch (err) {
            fail(err);
        }
    };

    const chooseFile = () => {
        setMenuAnchor(null);
        fileInput.current?.click();
    };

    return (
        <>
            <button
                type="button"
                aria-label="Change avatar"
                disabled={busy}
                onClick={(e) =>
                    avatarUrl ? setMenuAnchor(e.currentTarget) : chooseFile()
                }
                className="group relative shrink-0 cursor-pointer rounded-full p-0 border-0 bg-transparent"
            >
                <Avatar
                    src={avatarUrl ?? undefined}
                    alt={displayName}
                    sx={{ width: 56, height: 56, fontSize: 24 }}
                >
                    {displayName.charAt(0).toUpperCase()}
                </Avatar>
                <span
                    className={`absolute inset-0 flex items-center justify-center rounded-full bg-stone-900/50 text-fixed-white transition-opacity ${busy ? "opacity-100" : "opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100"}`}
                >
                    {busy ? (
                        <CircularProgress size={20} color="inherit" />
                    ) : (
                        <PhotoCameraOutlined fontSize="small" />
                    )}
                </span>
            </button>
            <input
                ref={fileInput}
                type="file"
                accept={ACCEPTED_TYPES.join(",")}
                hidden
                onChange={(e) => {
                    onFileChosen(e.target.files?.[0]);
                    e.target.value = "";
                }}
            />
            <Menu
                anchorEl={menuAnchor}
                open={menuAnchor !== null}
                onClose={() => setMenuAnchor(null)}
            >
                <MenuItem onClick={chooseFile}>Upload new photo</MenuItem>
                <MenuItem onClick={onRemove}>Remove photo</MenuItem>
            </Menu>
        </>
    );
}
