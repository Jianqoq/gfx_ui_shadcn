import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");
const styles = [
  { id: "uniform-pixels", size: 14, leading: "28px" },
  { id: "mixed-pixels", size: 22, leading: "28px" },
  { id: "mixed-unitless", size: 22, leading: 2 },
];

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24, display: "grid", gap: 16, justifyItems: "start", fontFamily: "Inter" }}>
    {styles.map(({ id, size, leading }) => (
      <Badge key={id} data-testid={id}>
        <span data-line-box="" style={{ fontSize: 14, lineHeight: leading }}>
          {"small "}<span style={{ fontSize: size, fontWeight: 700 }}>BIG</span>{" small"}
          <span data-baseline="" style={{ display: "inline-block", width: 0, height: 0 }} />
        </span>
      </Badge>
    ))}
  </main>,
);
