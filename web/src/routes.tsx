import { Navigate, Outlet } from "react-router";

import Landing from "layouts/Landing";
import Install from "layouts/Install";
import ForgotPassword from "views/ForgotPassword";
import Game from "views/Speedupdate/Game";
import Login from "views/Login";
import Launcher from "views/Speedupdate/Launcher";
import Dashboard from "layouts/Dashboard";
import ListRepo from "views/Speedupdate/Repos";
import PluginStore from "views/Speedupdate/PluginStore";
import PluginManager from "views/Speedupdate/PluginManager";

import { useAuth } from "context/Auth";

function PrivateRoutes() {
  const user = useAuth();
  return user.token ? <Outlet /> : <Navigate to="/login" replace />;
}

function InstalledRoutes({ isInstalled }: { isInstalled: boolean }) {
  return isInstalled ? <Outlet /> : <Navigate to="/install" replace />;
}

function UninstalledRoutes({ isInstalled }: { isInstalled: boolean }) {
  return isInstalled ? <Navigate to="/" replace /> : <Outlet />;
}

function InstalledSpeedupdate({ isInstalled }: { isInstalled: boolean }) {
  return isInstalled ? <Navigate to="/admin/install" replace /> : <Outlet />;
}

const routes = (isInstalled: boolean) => [
  { path: "/", element: <Landing /> },
  {
    element: <InstalledRoutes isInstalled={isInstalled} />,
    children: [
      { path: "login", element: <Login /> },
      { path: "forgot", element: <ForgotPassword /> },
      {
        element: <PrivateRoutes />,
        children: [
          {
            path: "/dashboard",
            element: <Dashboard />,
            children: [
              { index: true, element: <ListRepo /> },
              { path: ":repo/game", element: <Game /> },
              { path: ":repo/launcher", element: <Launcher /> },
              { path: ":repo/plugins", element: <PluginStore /> },
              { path: "pluginmanagement", element: <PluginManager /> },
            ],
          },
          {
            path: "/:repo",
            element: <Dashboard />,
            children: [
              { path: "game", element: <Game /> },
              { path: "launcher", element: <Launcher /> },
              { path: "plugins", element: <PluginStore /> },
            ],
          },
        ],
      },
    ],
  },
  {
    element: <UninstalledRoutes isInstalled={isInstalled} />,
    children: [{ path: "/install", element: <Install /> }],
  },
];

export default routes;
