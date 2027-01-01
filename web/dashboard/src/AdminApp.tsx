/**
 * The admin page. It is built and served apart from the public website
 * (docs/DASHBOARD.md §16.7), so that the website contains nothing of it.
 */
import { QueryClientProvider } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";

import { AdminHeader, Page } from "./components/Layout";
import { PageSpinner } from "./components/ui";
import { queryClient } from "./lib/queryClient";
import { useAccount } from "./lib/session";
import { ThemeProvider } from "./lib/theme";
import { AdminAccountDetail, AdminAccounts } from "./pages/Admin";
import { AdminLogin } from "./pages/AdminLogin";
import { Audit } from "./pages/Audit";
import { Logs } from "./pages/Logs";
import { Monitoring } from "./pages/Monitoring";

/** Hides pages that could only show errors. The server checks every call itself. */
function AdminOnly({ children }: { children: ReactNode }) {
  const account = useAccount();
  if (account.isPending) return <PageSpinner />;
  if (!account.data?.isAdmin) return <AdminLogin signedInAs={account.data?.email ?? null} />;
  return <>{children}</>;
}

function Shell() {
  const account = useAccount();

  return (
    <Page header={<AdminHeader account={account.data} />}>
      <AdminOnly>
        <Routes>
          <Route path="/admin" element={<AdminAccounts />} />
          <Route path="/admin/accounts/:email" element={<AdminAccountDetail />} />
          <Route path="/admin/monitor" element={<Monitoring />} />
          <Route path="/admin/audit" element={<Audit />} />
          <Route path="/admin/logs" element={<Logs />} />
          <Route path="*" element={<Navigate to="/admin" replace />} />
        </Routes>
      </AdminOnly>
    </Page>
  );
}

export function AdminApp() {
  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider>
        <BrowserRouter>
          <Shell />
        </BrowserRouter>
      </ThemeProvider>
    </QueryClientProvider>
  );
}
