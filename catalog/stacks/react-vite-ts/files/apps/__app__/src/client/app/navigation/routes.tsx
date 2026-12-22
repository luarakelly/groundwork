import { createBrowserRouter, type RouteObject } from "react-router";
import { HomePage } from "@/pages/home";
import { paths } from "./paths";

export const routes: RouteObject[] = [{ path: paths.home(), element: <HomePage /> }];

export const router = createBrowserRouter(routes, { basename: import.meta.env.BASE_URL });
