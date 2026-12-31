// SPDX-License-Identifier: Elastic-2.0

import { Outlet, createRootRoute, createRoute, createRouter } from '@tanstack/react-router';
import { DashboardPage } from './routes/dashboard';

function RootLayout() {
  return <Outlet />;
}

const rootRoute = createRootRoute({
  component: RootLayout,
});

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  component: DashboardPage,
});

const routeTree = rootRoute.addChildren([indexRoute]);

export const router = createRouter({ routeTree });

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
