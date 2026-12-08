import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { Alert, AlertTitle, AlertDescription } from "./generated/components/alert";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");

createRoot(document.getElementById("root")!).render(
  <main style={{ margin: 24, display: "grid", gap: 16, width: 300, fontFamily: "Inter", justifyItems: "start" }}>
    <div><Badge><span data-testid="badge">Verified</span></Badge></div>
    <Alert>
      <AlertTitle><span data-testid="title">Account</span></AlertTitle>
      <AlertDescription><span data-testid="description">Changed</span></AlertDescription>
    </Alert>
  </main>,
);
