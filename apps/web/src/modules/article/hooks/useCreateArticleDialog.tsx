import {
    Button,
    Dialog,
    DialogActions,
    DialogContent,
    DialogTitle,
    TextField,
} from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";
import toast from "react-hot-toast";
import {
    getListUserArticlesQueryKey,
    useCreateArticle,
} from "#/api/articles/articles";
import { FetchError } from "#/api/fetcher";

/** Asks for a title, creates the article and opens it in the editor. */
export function useCreateArticleDialog() {
    const navigate = useNavigate();
    const queryClient = useQueryClient();
    const createMutation = useCreateArticle();
    const [open, setOpen] = useState(false);
    const [title, setTitle] = useState("");

    const close = () => {
        setOpen(false);
        setTitle("");
    };

    const create = async () => {
        if (!title.trim()) return;
        try {
            const result = await createMutation.mutateAsync({
                data: { title: title.trim() },
            });
            close();
            await queryClient.invalidateQueries({
                queryKey: getListUserArticlesQueryKey(),
            });
            if (result.data?.slug) {
                navigate({
                    to: "/user/articles/$slug",
                    params: { slug: result.data.slug },
                });
            }
        } catch (err) {
            const message =
                err instanceof FetchError && err.message
                    ? err.message
                    : "Failed to create article.";
            toast.error(message, { id: "article-create-error" });
        }
    };

    const dialog = (
        <Dialog open={open} onClose={close} maxWidth="sm" fullWidth>
            <DialogTitle>New article</DialogTitle>
            <DialogContent>
                <TextField
                    autoFocus
                    fullWidth
                    label="Title"
                    value={title}
                    onChange={(e) => setTitle(e.target.value)}
                    onKeyDown={(e) => {
                        if (e.key === "Enter") create();
                    }}
                    sx={{ mt: 1 }}
                />
            </DialogContent>
            <DialogActions>
                <Button onClick={close}>Cancel</Button>
                <Button
                    onClick={create}
                    variant="contained"
                    disabled={!title.trim() || createMutation.isPending}
                >
                    Create
                </Button>
            </DialogActions>
        </Dialog>
    );

    return { open: () => setOpen(true), dialog };
}
