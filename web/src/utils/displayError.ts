import { Code, ConnectError } from "@connectrpc/connect";

export function isConnectionError(error: unknown): boolean {
  const connectError = ConnectError.from(error);
  return (
    connectError.code === Code.Unavailable ||
    /network error|failed to fetch|load failed|networkerror|connection closed/i.test(
      connectError.rawMessage,
    )
  );
}

export function displayError(error: unknown): string {
  const connectError = ConnectError.from(error);
  const message = connectError.rawMessage;
  if (isConnectionError(error)) {
    return "Unable to connect to the server. Check your connection and try again.";
  }
  if (!message || message.startsWith("{") || message.startsWith("[")) {
    return "Something went wrong. Please try again.";
  }
  return message;
}
