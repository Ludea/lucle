import { useState } from "react";
import { useLocation } from "react-router";
import Button from "@mui/material/Button";
import Box from "@mui/material/Box";
import LinearProgress from "@mui/material/LinearProgress";
import Stack from "@mui/material/Stack";
import Paper from "@mui/material/Paper";
import Alert from "@mui/material/Alert";
import Typography from "@mui/material/Typography";
import InputLabel from "@mui/material/InputLabel";
import MenuItem from "@mui/material/MenuItem";
import FormControl from "@mui/material/FormControl";
import Select from "@mui/material/Select";
import { DropzoneArea } from "mui2-file-dropzone";
import { Platforms } from "gen/speedupdate_pb";

import SpeedupdateTables from "components/Speedupdate/SpeedupdateTables";
import { displayError } from "utils/displayError";

function Game() {
  const location = useLocation();
  const platforms = (location.state as { platformsEnum?: Platforms[] })?.platformsEnum ?? [];
  const [key, setKey] = useState(0);
  const [uploadProgression, setUploadProgression] = useState<number | null>(null);
  const [uploadBinariesHost, setUploadBinariesHost] = useState(0);
  const [files, setFiles] = useState<File[]>([]);
  const [uploadError, setUploadError] = useState<string | null>(null);
  const [currentRepo] = useState<Map<string, string[]>>(
    (() => {
      const saved = localStorage.getItem("current_repo");
      if (!saved) return new Map();
      const parsed = JSON.parse(saved);
      const map = new Map<string, string[]>();
      map.set(parsed.repo_name, parsed.platforms);
      return map;
    })(),
  );

  const uploadFile = () => {
    setUploadError(null);
    setUploadProgression(0);
    const platforms: Record<number, string> = {
      0: "win64",
      1: "macos_x64_86",
      2: "macos_arm64",
      3: "linux",
    };
    const current_repo = currentRepo.keys().next().value as string;
    const formData = new FormData();
    files.forEach((f) => formData.append("files[]", f));

    const eventSource = new EventSource(
      `https://repo.marlin-atlas.ts.net/${current_repo}/game/progression`,
    );
    eventSource.onmessage = (event) => {
      const progress = Number(event.data);
      setUploadProgression(progress);
      if (progress >= 100) {
        eventSource.close();
        setUploadProgression(null);
        setFiles([]);
        setKey((prev) => prev + 1);
      }
    };
    eventSource.onerror = () => eventSource.close();

    fetch(
      `https://repo.marlin-atlas.ts.net/${current_repo}/binaries/${platforms[uploadBinariesHost]}`,
      { method: "POST", body: formData },
    )
      .then((response) => {
        if (!response.ok) throw new Error(`Upload failed (${response.status}). Please try again.`);
        setFiles([]);
        setUploadProgression(null);
        setKey((prev) => prev + 1);
        eventSource.close();
      })
      .catch((error: unknown) => {
        setUploadError(displayError(error));
        eventSource.close();
        setUploadProgression(null);
      });
  };

  if (currentRepo.size === 0) return null;

  return (
    <Stack spacing={2} sx={{ width: "100%", minWidth: 0 }}>
      <SpeedupdateTables binaryType="game" platforms={platforms} onError={() => {}} />
      <Paper variant="outlined" sx={{ p: { xs: 2, sm: 3 }, minWidth: 0 }}>
        <Stack spacing={2}>
          <Typography variant="h6">Upload binaries</Typography>
          {uploadError && (
            <Alert severity="error" onClose={() => setUploadError(null)}>
              {uploadError}
            </Alert>
          )}
          <FormControl variant="standard" sx={{ width: { xs: "100%", sm: 180 } }}>
            <InputLabel id="hosts">Hosts</InputLabel>
            <Select
              labelId="hosts"
              value={uploadBinariesHost}
              onChange={(e) => setUploadBinariesHost(Number(e.target.value))}
              label="Hosts"
            >
              <MenuItem value={0}>Win64</MenuItem>
              <MenuItem value={1}>Macos x86_64</MenuItem>
              <MenuItem value={2}>Macos aarch64</MenuItem>
              <MenuItem value={3}>Linux</MenuItem>
            </Select>
          </FormControl>
          <Box
            sx={{
              "& .MuiPaper-root": {
                bgcolor: "background.default",
                color: "text.primary",
                borderColor: "divider",
                backgroundImage: "none",
              },
              "& .MuiTypography-root": { color: "text.secondary" },
            }}
          >
            <DropzoneArea key={key} onChange={(newFiles) => setFiles(newFiles)} />
          </Box>
          <Box sx={{ width: "100%" }}>
            {uploadProgression !== null && (
              <LinearProgress variant="determinate" value={uploadProgression} />
            )}
            {uploadProgression === null && (
              <Button
                variant="contained"
                fullWidth
                disabled={files.length === 0}
                onClick={uploadFile}
              >
                Submit
              </Button>
            )}
          </Box>
        </Stack>
      </Paper>
    </Stack>
  );
}

export default Game;
