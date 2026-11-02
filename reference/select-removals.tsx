import * as React from "react";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "./generated/components/select";
import cases from "../tests/fixtures/select-removal-cases.json";
const labels = { a: "Alpha", b: "Beta", c: "Gamma", d: "Delta" };
export function SelectRemovals({ style, theme }) {
  const query = new URLSearchParams(location.search);
  const spec = cases.find(spec => spec.name === query.get("removal"));
  const [value, setValue] = React.useState(spec.initial);
  const initial = React.useRef(spec.initial).current;
  const [items, setItems] = React.useState(spec.empty ? [] : ["a", "b", "c"]);
  const [open, setOpen] = React.useState(false);
  const [condition, setCondition] = React.useState("");
  const events = React.useRef([]);
  const [revision, refresh] = React.useState(0);
  React.useEffect(() => {
    const change = (event: Event) => {
      const op = (event as CustomEvent<string>).detail;
      if (op === "open") setOpen(true);
      else if (op === "disabled" || op === "readonly") setCondition(op);
      else if (op === "remove-b") setItems(items => items.filter(item => item !== "b"));
      else if (op === "remove-a") setItems(items => items.filter(item => item !== "a"));
      else if (op === "swap") setItems(["c", "b", "a"]);
      else if (op === "clear") setItems([]);
      else if (op === "refill") setItems(["c", "d"]);
      else if (op === "restore-b") setItems(items => [...items, "b"]);
      else throw new Error(`Unknown removal operation: ${op}`);
    };
    window.addEventListener("select-removal-change", change);
    return () => window.removeEventListener("select-removal-change", change);
  }, []);
  return <main style={{ width: 1040, minHeight: 360 }}>
    <div className={`style-${style}`} style={{ ...theme("light"), padding: 24, minHeight: 360, background: "var(--background)", color: "var(--foreground)" }}>
      <section style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 8 }}>
        <label style={{ fontSize: 12, lineHeight: "16px" }}>removal</label>
        <Select {...(spec.controlled ? {value} : {defaultValue: initial})}
          open={open} onOpenChange={(next, details) => {
            events.current.push({kind:"open", value:next, reason:details.reason});
            setOpen(next); refresh(revision => revision + 1);
          }} multiple={spec.multiple} items={items.map(value => ({value, label: labels[value]}))}
          itemToStringLabel={value => labels[value] ?? value}
          disabled={condition === "disabled"} readOnly={condition === "readonly"}
          onValueChange={(next, details) => {
            events.current.push({kind:"value", value:next, reason:details.reason});
            if (details.reason === "none" && spec.cancel) details.cancel();
            else if (!spec.controlled || details.reason === "item-press") setValue(next);
            refresh(revision => revision + 1);
          }}>
          <SelectTrigger aria-label="removal" data-testid="removal-trigger" style={{width:220}}><SelectValue placeholder="Choose" /></SelectTrigger>
          <SelectContent data-testid="removal-popup" alignItemWithTrigger={query.get("align") !== "false"}>
            {items.map(value => <SelectItem key={value} value={value} data-testid={`removal-${value}`}>{labels[value]}</SelectItem>)}
          </SelectContent>
        </Select>
        <output data-testid="removal-state" style={{display:"none"}}>{JSON.stringify({value, open, events:events.current, revision})}</output>
      </section>
    </div>
  </main>;
}
