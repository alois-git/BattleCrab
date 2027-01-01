import { QueryClient } from "@tanstack/react-query";

import { ApiError } from "./api";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      refetchOnWindowFocus: false,
      // A 401 means the session is gone; retrying just delays the redirect.
      // `unavailable` is a feature switched off in the server's config, which
      // no retry will change — retrying only delays saying so.
      retry: (failureCount, error) =>
        !(error instanceof ApiError && (error.status === 401 || error.code === "unavailable")) &&
        failureCount < 2,
    },
  },
});
