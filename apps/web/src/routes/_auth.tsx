import { createFileRoute, Outlet, redirect } from "@tanstack/react-router";
import { getGetProfileQueryOptions } from "../api/auth/auth";
import { isUnauthorized } from "../hooks/useAuth";

export const Route = createFileRoute("/_auth")({
    beforeLoad: async ({ context, location }) => {
        try {
            await context.queryClient.fetchQuery(getGetProfileQueryOptions());
        } catch (error) {
            if (!isUnauthorized(error)) throw error;
            throw redirect({
                to: "/login",
                search: { redirect: location.href },
            });
        }
    },
    component: AuthLayout,
});

function AuthLayout() {
    return <Outlet />;
}
