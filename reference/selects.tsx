import { Forms } from "./forms";
import { SelectForms } from "./select-forms";
import { SelectAccessibility } from "./select-accessibility";
import { SelectRemovals } from "./select-removals";
import { Button } from "./generated/components/button";
import { Select as BaseSelect } from "@base-ui/react/select";
import * as React from "react";
import { Select, SelectTrigger, SelectValue, SelectContent, SelectGroup, SelectLabel, SelectItem, SelectSeparator } from "./generated/components/select";
import cases from "../tests/fixtures/select-cases.json";
export const OPTIONS = [{ value: "apple", label: "Apple" }, { value: "apricot", label: "Apricot", disabled: true }, { value: "banana", label: "Banana" }, { value: "blueberry", label: "Blueberry" }, { value: "cherry", label: "Cherry" }, { value: "long", label: "A very long selection label with details" }];
function Case({ spec, mode, directPortal = false }) {
  const id = `${mode}-${spec.id}`, events = React.useRef([]), [revision, refresh] = React.useState(0), [value, setValue] = React.useState(spec.value ?? (spec.multiple ? [] : null));
  const dynamic = new URLSearchParams(location.search).get("dynamic") === "true";
  const [items, setItems] = React.useState(() => (spec.longList ? Array.from({ length: 60 }, (_, i) => ({ value: `option-${i}`, label: dynamic && i === 1 ? "Zebra" : `Option ${i}` })) : OPTIONS).map((item, i) => ({ ...item, height: dynamic ? (i === 1 ? 64 : 40) : undefined })));
  React.useEffect(() => {
    if (!dynamic) return;
    const change = (event: Event) => {
      const op = (event as CustomEvent<string>).detail;
      setItems(previous => {
        if (op === "reheight") return previous.map(item => ({ ...item, height: item.value === "option-0" ? 64 : item.value === "option-1" ? 40 : item.height }));
        if (op === "reorder") return [...previous.slice(1), previous[0]];
        if (op === "replace") return previous.map(item => item.value === "option-5" ? { ...item, value: "replacement", label: "Replacement" } : item);
        if (op === "remove") return previous.filter(item => item.value !== "option-10");
        if (op === "append") return [...previous, ...[60, 61, 62].map(i => ({ value: `option-${i}`, label: `Option ${i}`, height: 40 }))];
        throw new Error(`Unknown Select fixture mutation: ${op}`);
      });
    };
    window.addEventListener("select-fixture-change", change);
    return () => window.removeEventListener("select-fixture-change", change);
  }, [dynamic]);
  const [portal,setPortal]=React.useState<HTMLElement|null>(null);
  const initial = React.useRef(value).current;
  const props = spec.controlled ? { value } : { defaultValue: initial };
  const report = (kind, v, d) => { events.current.push({ kind, value: v, reason: d.reason }); refresh(x => x + 1); if ((kind === "value" && spec.cancelValue) || (kind === "open" && spec.cancelOpen)) d.cancel(); };
  const query = new URLSearchParams(location.search);
  const finalFocusMode = query.get("final-focus");
  const finalTarget = React.useRef<HTMLElement | null>(null);
  const [focusCalls, setFocusCalls] = React.useState<string[]>([]);
  React.useLayoutEffect(() => {
    finalTarget.current = document.querySelector('[data-testid="focus-before"]');
  }, []);
  let finalFocus: React.ComponentProps<typeof SelectContent>["finalFocus"];
  if (finalFocusMode === "preserve") {
    finalFocus = false;
  } else if (finalFocusMode === "before") {
    finalFocus = finalTarget;
  } else if (finalFocusMode?.startsWith("resolve")) {
    finalFocus = interaction => {
      setFocusCalls(calls => [...calls, interaction]);
      if (finalFocusMode === "resolve-auto") return true;
      if (interaction === "keyboard") return finalTarget.current;
      return document.querySelector<HTMLElement>('[data-testid="focus-after"]');
    };
  }
  const side = query.get("position-side") as React.ComponentProps<typeof SelectContent>["side"] | null;
  const popupMinWidth = query.has("popup-min-width") ? Number(query.get("popup-min-width")) : undefined;
  const calculateOffsets = query.get("position-offsets") === "calculated";
  type Offset = Exclude<React.ComponentProps<typeof SelectContent>["sideOffset"], number | undefined>;
  const sideOffset: Offset = ({side, anchor, positioner}) =>
    anchor.height / 2 + (side === "top" ? 8 : 20) + (positioner.height < 300 ? 12 : 0);
  const alignOffset: Offset = ({side, positioner}) => positioner.width / 10 + (side === "top" ? -5 : 5);
  const content = <SelectContent
    data-testid={`${id}-content`}
    alignItemWithTrigger={query.get("align") !== "false"}
    side={side ?? undefined}
    sideOffset={calculateOffsets ? sideOffset : undefined}
    align={query.get("position-align") === "end" ? "end" : undefined}
    alignOffset={calculateOffsets ? alignOffset : Number(query.get("align-offset"))}
    finalFocus={finalFocus}
    style={popupMinWidth === undefined ? undefined : {minWidth: popupMinWidth}}>
        <SelectGroup data-testid={`${id}-group`}><SelectLabel data-testid={`${id}-label`}>Fruits</SelectLabel>{items.map(item => <SelectItem key={item.value} value={item.value} disabled={item.disabled} style={item.height === undefined ? undefined : { height: item.height }} data-testid={`${id}-${item.value}`}>{item.label}</SelectItem>)}<SelectSeparator data-testid={`${id}-separator`} /></SelectGroup>
      </SelectContent>;
  return <section data-testid={`${id}-case`} style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 8 }}>
    {!directPortal && <div ref={setPortal} style={{position:"absolute",width:0,height:0}} />}
    <label style={{ fontSize: 12, lineHeight: "16px" }}>{spec.id}</label>
    <Select {...props} items={items} multiple={spec.multiple} modal={query.get("modal") !== "false"} disabled={spec.disabled} readOnly={spec.readOnly} onValueChange={(v, d) => { report("value", v, d); if (!spec.controlled && !spec.cancelValue) setValue(v); }} onOpenChange={(v, d) => report("open", v, d)}>
      <SelectTrigger data-testid={`${id}-trigger`} aria-label={spec.id} aria-invalid={spec.invalid || undefined} size={spec.size || "default"} style={{ width: 220 }}><SelectValue data-testid={`${id}-value`} placeholder="Choose fruit" /></SelectTrigger>
      {directPortal ? content : portal && <BaseSelect.Portal container={portal}>{content}</BaseSelect.Portal>}
    </Select>
    <output data-testid={`${id}-state`} style={{ display: "none" }}>{JSON.stringify({ value, events: events.current, revision, focusCalls })}</output>
  </section>;
}
export function Selects({ style, theme }) { const query = new URLSearchParams(location.search), name = query.get("case"), mode = query.get("mode"); if (query.has("mixed-form")) return <Forms style={style} theme={theme} />; if (query.has("form")) return <SelectForms style={style} theme={theme} />; if (query.has("accessibility")) return <SelectAccessibility style={style} theme={theme} />; if (query.has("removal")) return <SelectRemovals style={style} theme={theme} />; return <main style={{ display: "flex", width: 1040, minHeight: 1100 }}>{["light", "dark"].filter(m => !mode || m === mode).map(m => <div key={m} className={`style-${style} ${m === "dark" ? "dark" : ""}`} style={{ ...theme(m), width: 520, minHeight: 1100, padding: 24, background: "var(--background)", color: "var(--foreground)", display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 20 }}>{query.get("focus") === "true" && <Button data-testid="focus-before">Before</Button>}{cases.filter(c => !name || c.id === name).map(c => <Case key={c.id} directPortal={query.get("focus") === "true"} spec={query.has("value") ? { ...c, value: query.get("value") || null } : c} mode={m} />)}{query.get("focus") === "true" && <Button data-testid="focus-after">After</Button>}</div>)}</main> }
