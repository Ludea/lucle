import { useContext } from "react";
import { SpeedupdateRPC } from "context/Speedupdate";
import SpeedupdateOptions from "components/Speedupdate/Options";
import VersionsTable from "components/Speedupdate/VersionsTable";
import PackagesTable from "components/Speedupdate/PackagesTable";
import BinariesTable from "components/Speedupdate/BinariesTable";
import { useSpeedupdateStatus } from "utils/useSpeedupdateStatus";
import { Platforms } from "gen/speedupdate_pb";
import { type RepoType } from "utils/platforms";
import { useState } from "react";
import Alert from "@mui/material/Alert";
import Box from "@mui/material/Box";

interface Props {
  binaryType: RepoType;
  platforms: Platforms[];
  onError: (err: string | null) => void;
}

export default function SpeedupdateTables({ binaryType, platforms, onError }: Props) {
  const client = useContext(SpeedupdateRPC);
  const [actionError, setActionError] = useState<string | null>(null);
  const handleError = (message: string | null) => {
    setActionError(message);
    onError(message);
  };

  const {
    currentRepo,
    setCurrentRepo,
    setPlatformsEnum,
    listVersions,
    listPackages,
    availableBinaries,
    currentVer,
    size,
    buildPath,
    setBuildPath,
    uploadPath,
    setUploadPath,
    error,
    setError,
    reconnecting,
  } = useSpeedupdateStatus(binaryType, platforms);

  return (
    <Box sx={{ width: "100%", minWidth: 0 }}>
      {reconnecting !== null && (
        <Alert severity="info" sx={{ mb: 2 }}>
          Connection lost. Reconnecting (attempt {reconnecting} of 3)…
        </Alert>
      )}
      {actionError && (
        <Alert
          severity="error"
          onClose={() => handleError(null)}
          sx={{ mb: 2, overflowWrap: "anywhere" }}
        >
          {actionError}
        </Alert>
      )}
      <SpeedupdateOptions
        binaryType={binaryType}
        currentRepo={currentRepo}
        setCurrentRepo={setCurrentRepo}
        setPlatformsEnum={setPlatformsEnum}
        currentVer={currentVer}
        size={size}
        buildPath={buildPath}
        setBuildPath={setBuildPath}
        uploadPath={uploadPath}
        setUploadPath={setUploadPath}
        error={error}
        setError={setError}
      />
      <VersionsTable
        client={client}
        currentRepo={currentRepo}
        listVersions={listVersions}
        type={binaryType}
        onError={handleError}
      />
      <PackagesTable
        client={client}
        currentRepo={currentRepo}
        listPackages={listPackages}
        type={binaryType}
        onError={handleError}
      />
      <BinariesTable
        client={client}
        currentRepo={currentRepo}
        availableBinaries={availableBinaries}
        buildPath={buildPath}
        type={binaryType}
        onError={handleError}
      />
    </Box>
  );
}
