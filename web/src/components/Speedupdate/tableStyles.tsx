import { styled } from "@mui/material/styles";
import Box from "@mui/material/Box";
import TableCell from "@mui/material/TableCell";
import Typography from "@mui/material/Typography";

export const SectionCard = styled(Box)(({ theme }) => ({
  minWidth: 0,
  width: "100%",
  boxSizing: "border-box",
  backgroundColor: (theme.vars || theme).palette.background.paper,
  border: `1px solid ${(theme.vars || theme).palette.divider}`,
  borderRadius: `calc(${theme.shape.borderRadius}px * 2)`,
  marginBottom: theme.spacing(2),
  overflow: "hidden",
}));

export const paginationStyles = {
  "& .MuiTablePagination-toolbar": {
    px: { xs: 1, sm: 2 },
    minHeight: { xs: 44, sm: 52 },
    justifyContent: { xs: "space-between", sm: "flex-end" },
  },
  "& .MuiTablePagination-spacer": { display: { xs: "none", sm: "block" } },
  "& .MuiTablePagination-actions": { ml: { xs: 0, sm: 2 } },
};

export const SectionLabel = styled(Typography)(({ theme }) => ({
  fontFamily: "JetBrains Mono, monospace",
  fontSize: "0.7rem",
  fontWeight: 700,
  letterSpacing: "0.12em",
  textTransform: "uppercase",
  color: (theme.vars || theme).palette.primary.main,
}));

export const MonoCell = styled(TableCell)({
  fontFamily: "JetBrains Mono, monospace",
  fontSize: "0.8rem",
});
