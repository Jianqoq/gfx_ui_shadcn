import {createRoot} from "react-dom/client";
import {Checkbox} from "./generated/components/checkbox";
import {Label} from "./generated/components/label";
import {THEMES} from "../upstream/themes";
import cases from "../tests/fixtures/label-content-layout-cases.json";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
const style = params.get("style") ?? "nova";
const mode = params.get("mode") ?? "light";
document.documentElement.classList.add("style-" + style);
if (mode === "dark") document.documentElement.classList.add("dark");
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value);
}

createRoot(document.getElementById("root")!).render(
  <main className="flex flex-col items-start" style={{padding:"28px 40px",gap:12}}>
    {cases.map(({id,text,width,rtl}) => (
      <Label key={id} data-testid={id+"-label"} dir={rtl?"rtl":"ltr"} style={{width}}>
        {text}<Checkbox data-testid={id+"-control"} aria-label={id} />
      </Label>
    ))}
  </main>
);
