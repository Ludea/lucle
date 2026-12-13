import * as React from "react";
import Box from "@mui/material/Box";
import TextField from "@mui/material/TextField";
import IconButton from "@mui/material/IconButton";
import InputAdornment from "@mui/material/InputAdornment";
import VisibilityIcon from "@mui/icons-material/Visibility";
import VisibilityOffIcon from "@mui/icons-material/VisibilityOff";

import type { DBInfos } from "layouts/Install";

// Stop mobile keyboards from altering identifiers
const RAW_INPUT = {
  autoCapitalize: "none",
  autoCorrect: "off",
  spellCheck: false,
};

const MAX_PORT = 65535;

function DatabaseInfo({
  dbInfos,
  setDBInfos,
}: {
  dbInfos: DBInfos | undefined;
  setDBInfos: (infos: DBInfos) => void;
}) {
  const [showPassword, setShowPassword] = React.useState<boolean>(false);

  const handleChange = (event: React.ChangeEvent<HTMLInputElement>) => {
    const { id, value } = event.target;
    setDBInfos({ ...dbInfos, [id]: value });
  };

  const handlePortChange = (event: React.ChangeEvent<HTMLInputElement>) => {
    const digits = event.target.value.replace(/\D/g, "");
    if (Number(digits) > MAX_PORT) return;
    // An empty field must stay undefined, not become 0
    setDBInfos({ ...dbInfos, port: digits ? Number(digits) : undefined });
  };

  return (
    <Box sx={{ display: "flex", flexDirection: "column", gap: 2 }}>
      <TextField
        fullWidth
        required
        id="dbName"
        label="Database name"
        value={dbInfos?.dbName ?? ""}
        slotProps={{ htmlInput: RAW_INPUT }}
        onChange={handleChange}
      />

      <Box sx={{ display: "flex", gap: 2 }}>
        <TextField
          required
          id="hostname"
          label="Hostname"
          value={dbInfos?.hostname ?? ""}
          slotProps={{ htmlInput: { ...RAW_INPUT, inputMode: "url" } }}
          onChange={handleChange}
          sx={{ flex: 1, minWidth: 0 }}
        />
        <TextField
          required
          id="port"
          label="Port"
          value={dbInfos?.port ?? ""}
          slotProps={{ htmlInput: { inputMode: "numeric" } }}
          onChange={handlePortChange}
          sx={{ width: 104 }}
        />
      </Box>

      <TextField
        fullWidth
        required
        id="username"
        name="db-username"
        label="Username"
        value={dbInfos?.username ?? ""}
        autoComplete="off"
        slotProps={{ htmlInput: RAW_INPUT }}
        onChange={handleChange}
      />

      <TextField
        fullWidth
        required
        id="password"
        name="db-password"
        label="Password"
        type={showPassword ? "text" : "password"}
        value={dbInfos?.password ?? ""}
        autoComplete="new-password"
        slotProps={{
          htmlInput: { ...RAW_INPUT, enterKeyHint: "go" },
          input: {
            endAdornment: (
              <InputAdornment position="end">
                <IconButton
                  edge="end"
                  aria-label={showPassword ? "Hide password" : "Show password"}
                  onClick={() => setShowPassword((prev) => !prev)}
                >
                  {showPassword ? <VisibilityOffIcon /> : <VisibilityIcon />}
                </IconButton>
              </InputAdornment>
            ),
          },
        }}
        onChange={handleChange}
      />
    </Box>
  );
}

export default DatabaseInfo;
