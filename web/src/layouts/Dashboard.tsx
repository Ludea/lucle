import Box from "@mui/material/Box";
import Stack from "@mui/material/Stack";
import AppNavbar from "components/AppNavbar";
import Header from "components/Header";
import SideMenu from "components/SideMenu";

import { Outlet } from "react-router";

export default function Dashboard() {
  return (
    <Box sx={{ display: "flex", minHeight: "100dvh", bgcolor: "background.default" }}>
      <SideMenu />
      <AppNavbar />
      {/* Main content */}
      <Box
        component="main"
        sx={{
          flexGrow: 1,
          minWidth: 0,
          bgcolor: "background.default",
          overflow: "auto",
        }}
      >
        <Stack
          spacing={2}
          sx={{
            alignItems: "center",
            mx: { xs: 1.5, sm: 3 },
            minWidth: 0,
            pb: 5,
            mt: { xs: 8, md: 0 },
          }}
        >
          <Header />
          <Outlet />
        </Stack>
      </Box>
    </Box>
  );
}
