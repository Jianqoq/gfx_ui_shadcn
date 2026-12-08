import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24, display: "grid", gap: 16, justifyItems: "start", fontFamily: "Inter" }}>
    {["black", "white", "red", "blue"].map(background => (
      <Badge key={background} data-testid={background} variant="outline"
        style={{ backgroundColor: background, color: "lime" }}>
        <span>MMM MMM MMM</span>
      </Badge>
    ))}
  </main>,
);
