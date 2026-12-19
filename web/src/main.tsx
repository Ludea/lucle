import { createRoot } from "react-dom/client";
import type {} from "@mui/x-date-pickers/themeAugmentation";
import type {} from "@mui/x-charts/themeAugmentation";
import type {} from "@mui/x-data-grid/themeAugmentation";
import { BrowserRouter } from "react-router";
import App from "App";
import CssBaseline from "@mui/material/CssBaseline";
import AppTheme from "shared-theme/AppTheme";
import {
  chartsCustomizations,
  dataGridCustomizations,
  datePickersCustomizations,
} from "theme/customizations";


// Context
import { LucleRPCProvider } from "context/Luclerpc";
import { SparusRPCProvider } from "context/Sparus";
import { SpeedupdateRPCProvider } from "context/Speedupdate";

const container = document.getElementById("root") as HTMLElement;
const root = createRoot(container);
const themeComponents = {
  ...chartsCustomizations,
  ...dataGridCustomizations,
  ...datePickersCustomizations,
};

root.render(
  <AppTheme themeComponents={themeComponents}>
    <CssBaseline enableColorScheme />
    <BrowserRouter>
      <LucleRPCProvider>
        <SparusRPCProvider>
          <SpeedupdateRPCProvider>
            <App />
          </SpeedupdateRPCProvider>
        </SparusRPCProvider>
      </LucleRPCProvider>
    </BrowserRouter>
  </AppTheme>,
);
