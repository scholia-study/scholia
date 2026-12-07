import { createFileRoute } from "@tanstack/react-router";
import { ArticleWorkspace } from "../modules/article";

export const Route = createFileRoute("/_auth/user/articles/")({
    component: ArticleWorkspace,
});
