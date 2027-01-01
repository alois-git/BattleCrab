import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, type SubmitEvent } from "react";

import { Alert, Button, Field } from "../components/ui";
import { ApiError, api, type Account } from "../lib/api";
import { AuthShell, messageFor } from "./Auth";

/** `signedInAs`: an account that is not an admin. */
export function AdminLogin({ signedInAs }: { signedInAs: string | null }) {
  const queryClient = useQueryClient();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");

  const login = useMutation({
    mutationFn: () => api.login(email, password),
    onSuccess: (account: Account) => queryClient.setQueryData(["me"], account),
  });

  const onSubmit = (e: SubmitEvent) => {
    e.preventDefault();
    login.mutate();
  };

  return (
    <AuthShell
      title="Administration"
      subtitle="Log in with an administrator account."
      footer="Players manage their account on the public website."
    >
      <form onSubmit={onSubmit} className="flex flex-col gap-3.5">
        {login.isError && <Alert kind="error">{loginError(login.error)}</Alert>}
        {signedInAs && !login.isError && (
          <Alert kind="error">{signedInAs} is not an administrator.</Alert>
        )}
        <Field
          label="Email"
          type="email"
          value={email}
          onChange={(e) => setEmail(e.target.value)}
          autoComplete="email"
          autoFocus
          required
        />
        <Field
          label="Password"
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          autoComplete="current-password"
          required
        />
        <Button type="submit" loading={login.isPending}>
          Log in
        </Button>
      </form>
    </AuthShell>
  );
}

/** This page has no captcha, so after too many attempts one has to wait. */
function loginError(error: unknown): string {
  const needsCaptcha = error instanceof ApiError && error.code === "captcha_required";
  return needsCaptcha ? "Too many attempts. Wait a few minutes and try again." : messageFor(error);
}
