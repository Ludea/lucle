import { useState, useContext, useRef, useEffect, type FormEvent } from "react";
import { useNavigate } from "react-router";

import Box from "@mui/material/Box";
import Stepper from "@mui/material/Stepper";
import Step from "@mui/material/Step";
import StepLabel from "@mui/material/StepLabel";
import Typography from "@mui/material/Typography";
import Button from "@mui/material/Button";
import Alert from "@mui/material/Alert";
import Paper from "@mui/material/Paper";
import CircularProgress from "@mui/material/CircularProgress";
import LinearProgress from "@mui/material/LinearProgress";
import CheckCircleOutlineIcon from "@mui/icons-material/CheckCircleOutlined";

import CreateDB from "views/Install/createDB";
import CreateDefaultUser from "views/Install/createUser";
import { createUser, createDB } from "utils/rpc";
import { LucleRPC } from "context/Luclerpc";

const steps = [
  {
    label: "Database",
    description: "Choose where Lucle stores its data.",
    action: "Create database",
  },
  {
    label: "Admin account",
    description: "Create the first user with full access.",
    action: "Create account",
  },
];

export interface DBInfos {
  dbName?: string;
  hostname?: string;
  port?: number;
  username?: string;
  password?: string;
}

interface InstallStepProps {
  step: number;
  selectedDB: number;
  setSelectedDB: (dbType: number) => void;
  setUsername: (user: string) => void;
  setPassword: (pass: string) => void;
  setConfirmPassword: (confirmPass: string) => void;
  setPasswordStrength: (strength: number) => void;
  setEmail: (email: string) => void;
  dbInfos: DBInfos | undefined;
  setDBInfos: (infos: DBInfos) => void;
}

const SQLITE_DB = 2;
const MIN_PASSWORD_STRENGTH = 3;
const REDIRECT_DELAY_MS = 5000;

function InstallStep({
  step,
  selectedDB,
  setSelectedDB,
  setUsername,
  setPassword,
  setConfirmPassword,
  setPasswordStrength,
  setEmail,
  dbInfos,
  setDBInfos,
}: InstallStepProps) {
  switch (step) {
    case 1:
      return (
        <CreateDB
          dbInfos={dbInfos}
          setDBInfos={setDBInfos}
          setSelectedDB={setSelectedDB}
          selectedDB={selectedDB}
        />
      );
    case 2:
      return (
        <CreateDefaultUser
          user={setUsername}
          password={setPassword}
          confirmPassword={setConfirmPassword}
          passwordStrength={setPasswordStrength}
          email={setEmail}
        />
      );
    default:
      return null;
  }
}

function validateStep0(selectedDB: number, dbInfos: DBInfos | undefined): string {
  if (selectedDB === SQLITE_DB) {
    if (!dbInfos?.dbName?.trim()) return "Please enter a database file path";
  } else {
    if (!dbInfos?.dbName?.trim()) return "Please enter a database name";
    if (!dbInfos?.hostname?.trim()) return "Please enter a host";
    if (!dbInfos?.port) return "Please enter a port";
    if (!dbInfos?.username?.trim()) return "Please enter a database username";
    if (!dbInfos?.password) return "Please enter a database password";
  }
  return "";
}

function validateStep1(username: string, password: string, confirmPassword: string): string {
  if (!username.trim()) return "Username is required";
  if (!password) return "Password is required";
  if (password !== confirmPassword) return "Passwords do not match";
  return "";
}

export default function Install() {
  const [username, setUsername] = useState<string>("");
  const [password, setPassword] = useState<string>("");
  const [confirmPassword, setConfirmPassword] = useState<string>("");
  const [passwordStrength, setPasswordStrength] = useState<number>(0);
  const [email, setEmail] = useState<string>("");
  const [error, setError] = useState<string>("");
  const [loading, setLoading] = useState<boolean>(false);
  const [dbInfos, setDBInfos] = useState<DBInfos | undefined>(undefined);
  const [activeStep, setActiveStep] = useState<number>(0);
  const [selectedDB, setSelectedDB] = useState<number>(0);
  const navigate = useNavigate();
  const client = useContext(LucleRPC);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Cancel the pending redirect if the user leaves the page first
  useEffect(
    () => () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    },
    [],
  );

  const handleSetSelectedDB = (dbType: number) => {
    setSelectedDB(dbType);
    setDBInfos(undefined); // reset infos on DB type change
  };

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (loading) return;
    setError("");

    switch (activeStep) {
      case 0: {
        const validationError = validateStep0(selectedDB, dbInfos);
        if (validationError) {
          setError(validationError);
          return;
        }
        setLoading(true);
        createDB(client, selectedDB, dbInfos?.dbName ?? "", dbInfos)
          .then(() => {
            setActiveStep((prev) => prev + 1);
          })
          .catch((err: { rawMessage: string }) => {
            setError(err.rawMessage);
          })
          .finally(() => {
            setLoading(false);
          });
        break;
      }
      case 1: {
        const validationError = validateStep1(username, password, confirmPassword);
        if (validationError) {
          setError(validationError);
          return;
        }
        setLoading(true);
        createUser(client, username, password, email, "admin")
          .then(() => {
            setActiveStep((prev) => prev + 1);
            timerRef.current = setTimeout(() => navigate("/"), REDIRECT_DELAY_MS);
          })
          .catch((err: { rawMessage: string }) => {
            setError(err.rawMessage);
          })
          .finally(() => {
            setLoading(false);
          });
        break;
      }
      default:
        break;
    }
  };

  const isFinished = activeStep === steps.length;
  const isLastStep = activeStep === steps.length - 1;
  const isWeakPassword = isLastStep && passwordStrength < MIN_PASSWORD_STRENGTH;

  return (
    <Box
      sx={{
        minHeight: "100dvh",
        display: "flex",
        alignItems: { xs: "stretch", sm: "center" },
        justifyContent: "center",
        bgcolor: { xs: "background.paper", sm: "background.default" },
        p: { xs: 0, sm: 2 },
      }}
    >
      <Paper
        sx={{
          width: "100%",
          maxWidth: { sm: 560 },
          boxSizing: "border-box",
          px: { xs: 2, sm: 5 },
          pt: { xs: 3, sm: 5 },
          pb: { xs: 0, sm: 5 },
          borderRadius: { xs: 0, sm: 2 },
          boxShadow: { xs: "none", sm: 3 },
          backgroundImage: "none",
          display: "flex",
          flexDirection: "column",
        }}
      >
        <Typography
          variant="h5"
          component="h1"
          sx={{ fontWeight: 600, mb: 3, textAlign: { xs: "left", sm: "center" } }}
        >
          Lucle setup
        </Typography>

        <Stepper activeStep={activeStep} alternativeLabel sx={{ mb: 4 }}>
          {steps.map(({ label }, index) => (
            <Step key={label}>
              <StepLabel error={index === activeStep && Boolean(error)}>{label}</StepLabel>
            </Step>
          ))}
        </Stepper>

        {isFinished ? (
          <Box
            role="status"
            sx={{
              flex: 1,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              textAlign: "center",
              gap: 2,
              pb: { xs: 3, sm: 0 },
            }}
          >
            <CheckCircleOutlineIcon color="success" sx={{ fontSize: 64 }} />
            <Typography variant="h6">Setup complete</Typography>
            <Typography variant="body2" color="text.secondary">
              Redirecting to the home page…
            </Typography>
            <LinearProgress sx={{ width: "100%", maxWidth: 240 }} />
            <Button variant="contained" size="large" onClick={() => navigate("/")}>
              Go to home page
            </Button>
          </Box>
        ) : (
          <Box
            component="form"
            noValidate
            onSubmit={handleSubmit}
            sx={{ display: "flex", flexDirection: "column", flex: 1 }}
          >
            <Box sx={{ flex: 1 }}>
              <Typography variant="body2" color="text.secondary" sx={{ mb: 2 }}>
                {steps[activeStep].description}
              </Typography>
              <InstallStep
                step={activeStep + 1}
                selectedDB={selectedDB}
                setSelectedDB={handleSetSelectedDB}
                setUsername={setUsername}
                setPassword={setPassword}
                setConfirmPassword={setConfirmPassword}
                setPasswordStrength={setPasswordStrength}
                setEmail={setEmail}
                dbInfos={dbInfos}
                setDBInfos={setDBInfos}
              />
            </Box>

            {/* Sticky on mobile so errors and actions stay visible */}
            <Box
              sx={{
                position: { xs: "sticky", sm: "static" },
                bottom: 0,
                zIndex: 1,
                bgcolor: "background.paper",
                mx: { xs: -2, sm: 0 },
                px: { xs: 2, sm: 0 },
                pt: 2,
                pb: { xs: "calc(16px + env(safe-area-inset-bottom, 0px))", sm: 0 },
                mt: 2,
                borderTop: { xs: 1, sm: 0 },
                borderColor: "divider",
              }}
            >
              {error && (
                <Alert severity="error" sx={{ mb: 2, overflowWrap: "anywhere" }}>
                  {error}
                </Alert>
              )}

              {isWeakPassword && password && (
                <Typography variant="caption" color="text.secondary" component="p" sx={{ mb: 1 }}>
                  Choose a stronger password to continue.
                </Typography>
              )}

              <Box sx={{ display: "flex", justifyContent: "space-between", gap: 2 }}>
                {activeStep > 0 && (
                  <Button
                    variant="outlined"
                    size="large"
                    disabled={loading}
                    onClick={() => {
                      setError("");
                      // The user form remounts empty, so drop its stale values
                      setUsername("");
                      setPassword("");
                      setConfirmPassword("");
                      setPasswordStrength(0);
                      setEmail("");
                      setActiveStep((prev) => prev - 1);
                    }}
                  >
                    Back
                  </Button>
                )}
                <Button
                  type="submit"
                  variant="contained"
                  size="large"
                  disabled={loading || isWeakPassword}
                  sx={{ flex: { xs: 1, sm: "0 0 auto" }, ml: "auto", minHeight: 48 }}
                  startIcon={loading ? <CircularProgress size={16} color="inherit" /> : null}
                >
                  {steps[activeStep].action}
                </Button>
              </Box>
            </Box>
          </Box>
        )}
      </Paper>
    </Box>
  );
}
