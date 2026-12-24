import { createFileRoute, Link } from "@tanstack/react-router";
import { useState } from "react";
import { useRegister } from "../api/auth/auth";
import { FetchError } from "../api/fetcher";
import { Turnstile } from "../components/Turnstile";
import config from "../config";
import { SEO_COPY, seoHead } from "../modules/seo";
import { oauthHref, parseReturnPath } from "../returnPath";

const turnstileEnabled = Boolean(config.TURNSTILE_SITE_KEY);

interface RegisterSearch {
    redirect?: string;
}

export const Route = createFileRoute("/register")({
    validateSearch: (search: Record<string, unknown>): RegisterSearch => ({
        redirect: parseReturnPath(search.redirect),
    }),
    head: () =>
        seoHead({
            title: SEO_COPY.auth.register,
            path: "/register",
            noindex: true,
        }),
    component: RegisterPage,
});

function RegisterPage() {
    const { redirect: returnPath } = Route.useSearch();
    const [email, setEmail] = useState("");
    const [displayName, setDisplayName] = useState("");
    const [password, setPassword] = useState("");
    const [error, setError] = useState("");
    const [success, setSuccess] = useState(false);
    const [turnstileToken, setTurnstileToken] = useState<string | null>(null);
    // Tokens are single-use; remount the widget after a failed submit so
    // the retry gets a fresh one.
    const [turnstileGeneration, setTurnstileGeneration] = useState(0);

    const registerMutation = useRegister();

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setError("");
        try {
            await registerMutation.mutateAsync({
                data: {
                    email,
                    display_name: displayName,
                    password,
                    turnstile_token: turnstileToken ?? undefined,
                    redirect: returnPath,
                },
            });
            setSuccess(true);
        } catch (err) {
            if (turnstileEnabled) {
                setTurnstileToken(null);
                setTurnstileGeneration((n) => n + 1);
            }
            if (err instanceof FetchError) {
                setError(err.message);
            } else {
                setError("Something went wrong. Please try again.");
            }
        }
    };

    if (success) {
        return (
            <div className="flex items-center justify-center min-h-[calc(100vh-3rem)]">
                <div className="w-full max-w-sm px-8 text-center">
                    <h1 className="text-2xl font-bold text-stone-900 mb-4">
                        Check your email
                    </h1>
                    <p className="text-stone-600 mb-4">
                        We've sent an email to <strong>{email}</strong>. Follow
                        the link inside to continue.
                    </p>
                    <Link
                        to="/login"
                        search={{ redirect: returnPath }}
                        className="text-sm underline text-stone-500 hover:text-stone-700"
                    >
                        Back to login
                    </Link>
                </div>
            </div>
        );
    }

    return (
        <div className="flex items-center justify-center min-h-[calc(100vh-3rem)]">
            <div className="w-full max-w-sm px-8">
                <h1 className="text-2xl font-bold text-stone-900 mb-6">
                    Create an account
                </h1>

                {error && (
                    <div className="mb-4 p-3 rounded bg-red-50 text-red-800 text-sm border border-red-200">
                        {error}
                    </div>
                )}

                <form onSubmit={handleSubmit} className="space-y-4">
                    <div>
                        <label
                            htmlFor="register-display-name"
                            className="block text-sm text-stone-600 mb-1"
                        >
                            Display name
                        </label>
                        <input
                            id="register-display-name"
                            type="text"
                            value={displayName}
                            onChange={(e) => setDisplayName(e.target.value)}
                            required
                            className="w-full px-3 py-2 border border-stone-300 rounded bg-white focus:outline-none focus:ring-2 focus:ring-stone-400"
                        />
                    </div>
                    <div>
                        <label
                            htmlFor="register-email"
                            className="block text-sm text-stone-600 mb-1"
                        >
                            Email
                        </label>
                        <input
                            id="register-email"
                            type="email"
                            value={email}
                            onChange={(e) => setEmail(e.target.value)}
                            required
                            className="w-full px-3 py-2 border border-stone-300 rounded bg-white focus:outline-none focus:ring-2 focus:ring-stone-400"
                        />
                    </div>
                    <div>
                        <label
                            htmlFor="register-password"
                            className="block text-sm text-stone-600 mb-1"
                        >
                            Password
                        </label>
                        <input
                            id="register-password"
                            type="password"
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                            required
                            minLength={8}
                            className="w-full px-3 py-2 border border-stone-300 rounded bg-white focus:outline-none focus:ring-2 focus:ring-stone-400"
                        />
                        <p className="text-xs text-stone-400 mt-1">
                            At least 8 characters
                        </p>
                    </div>
                    {turnstileEnabled && (
                        <Turnstile
                            key={turnstileGeneration}
                            siteKey={config.TURNSTILE_SITE_KEY}
                            onToken={setTurnstileToken}
                        />
                    )}
                    <button
                        type="submit"
                        disabled={
                            registerMutation.isPending ||
                            (turnstileEnabled && !turnstileToken)
                        }
                        className="w-full py-2 rounded bg-stone-800 text-white hover:bg-stone-700 transition-colors disabled:opacity-50"
                    >
                        {registerMutation.isPending
                            ? "Creating account..."
                            : "Create account"}
                    </button>
                </form>

                <div className="mt-4 space-y-2">
                    <a
                        href={oauthHref("github", returnPath)}
                        className="block w-full py-2 text-center rounded border border-stone-300 bg-white hover:bg-stone-50 transition-colors text-stone-800"
                    >
                        Sign up with GitHub
                    </a>
                    <a
                        href={oauthHref("google", returnPath)}
                        className="block w-full py-2 text-center rounded border border-[#EA4335] bg-[#EA4335] hover:bg-[#C5221F] hover:border-[#C5221F] transition-colors text-white"
                    >
                        Sign up with Google
                    </a>
                </div>

                <p className="mt-4 text-xs text-stone-400">
                    By creating an account, you agree to the{" "}
                    <Link
                        to="/terms"
                        className="underline hover:text-stone-600"
                    >
                        Terms of Service
                    </Link>{" "}
                    and{" "}
                    <Link
                        to="/privacy"
                        className="underline hover:text-stone-600"
                    >
                        Privacy policy
                    </Link>
                    .
                </p>

                <p className="mt-4 text-sm text-stone-500">
                    Already have an account?{" "}
                    <Link
                        to="/login"
                        search={{ redirect: returnPath }}
                        className="underline hover:text-stone-700"
                    >
                        Log in
                    </Link>
                </p>
            </div>
        </div>
    );
}
