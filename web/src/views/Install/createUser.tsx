import { useState } from "react";
import Box from "@mui/material/Box";
import TextField from "@mui/material/TextField";
import IconButton from "@mui/material/IconButton";
import InputAdornment from "@mui/material/InputAdornment";
import VisibilityIcon from "@mui/icons-material/Visibility";
import VisibilityOffIcon from "@mui/icons-material/VisibilityOff";

import PasswordStrengthBar from "react-password-strength-bar";

interface CreateDefaultUserProps {
  user: (value: string) => void;
  password: (value: string) => void;
  confirmPassword: (value: string) => void;
  email: (value: string) => void;
  passwordStrength: (score: number) => void;
}

// Stop mobile keyboards from altering identifiers
const RAW_INPUT = {
  autoCapitalize: "none",
  autoCorrect: "off",
  spellCheck: false,
};

export default function CreateDefaultUser({
  user,
  password,
  confirmPassword,
  email,
  passwordStrength,
}: CreateDefaultUserProps) {
  const [passwd, setPasswd] = useState<string>("");
  const [confirm, setConfirm] = useState<string>("");
  const [showPassword, setShowPassword] = useState<boolean>(false);

  const mismatch = confirm !== "" && confirm !== passwd;
  const passwordType = showPassword ? "text" : "password";

  return (
    <Box sx={{ display: "flex", flexDirection: "column", gap: 2.5 }}>
      <TextField
        id="login"
        name="username"
        label="Username"
        fullWidth
        autoComplete="username"
        slotProps={{ htmlInput: RAW_INPUT }}
        onChange={(e) => user(e.target.value)}
      />

      <Box>
        <TextField
          id="password"
          name="password"
          label="Password"
          type={passwordType}
          fullWidth
          autoComplete="new-password"
          slotProps={{
            htmlInput: RAW_INPUT,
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
          onChange={(e) => {
            setPasswd(e.target.value);
            password(e.target.value);
          }}
        />
        <PasswordStrengthBar password={passwd} onChangeScore={(score) => passwordStrength(score)} />
      </Box>

      <TextField
        id="password-confirm"
        name="password-confirm"
        label="Confirm password"
        type={passwordType}
        fullWidth
        autoComplete="new-password"
        error={mismatch}
        helperText={mismatch ? "Passwords do not match" : undefined}
        slotProps={{ htmlInput: RAW_INPUT }}
        onChange={(e) => {
          setConfirm(e.target.value);
          confirmPassword(e.target.value);
        }}
      />

      <TextField
        id="email"
        name="email"
        label="Email"
        type="email"
        fullWidth
        autoComplete="email"
        slotProps={{ htmlInput: { ...RAW_INPUT, enterKeyHint: "go" } }}
        onChange={(e) => email(e.target.value)}
      />
    </Box>
  );
}
