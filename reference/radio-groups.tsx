import * as React from "react";
import { RadioGroup, RadioGroupItem } from "./generated/components/radio-group";
import { DirectionProvider, useDirection } from "./generated/components/direction";
import targets from "../tests/fixtures/radio-targets.json";

function Selection({ id, kind, log }) {
  const [value, setValue] = React.useState("b");
  const [values, setValues] = React.useState<string[]>([]);
  const disabled = kind === "disabled", readOnly = kind === "readonly";
  return <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
    <div style={{ fontSize: 14, lineHeight: "20px", fontWeight: 500 }}>{kind}</div>
    <RadioGroup data-testid={id} aria-label={kind} name={id} value={value}
      disabled={disabled} readOnly={readOnly} required={kind === "required"}
      onValueChange={(next, event) => {
        setValues(old => [...old, next]);
        if (kind === "veto") event.cancel();
        else if (kind === "reentrant") setValue("c");
        else if (kind !== "controlled") setValue(next);
      }}>
      {["a", "b", "c", "d"].map(option => <label key={option}
        style={{ display: "flex", gap: 8, alignItems: "center", fontSize: 14, lineHeight: "20px" }}>
        <RadioGroupItem value={option} data-testid={`${id}-${option}`} aria-label={`${kind} ${option}`}
          disabled={option === "d"} style={kind === "hidden" && option === "c" ? { display: "none" } : undefined} />
        <span>{option.toUpperCase()}</span>
      </label>)}
    </RadioGroup>
    {log && <output data-testid={`${id}-state`}>{JSON.stringify({ value, values })}</output>}
  </div>;
}
function DirectionState({ id }) {
  const direction = useDirection();
  return <span data-testid={id}>{direction}</span>;
}
function ResetForm({ id, defaultValue }: { id: string; defaultValue?: string }) {
  const form = React.useRef<HTMLFormElement>(null);
  const changes = React.useRef<string[]>([]);
  return <form ref={form} data-testid={id} data-changes="[]">
    <RadioGroup name="choice" defaultValue={defaultValue} required onValueChange={value => {
      changes.current.push(value);
      form.current!.dataset.changes = JSON.stringify(changes.current);
    }}>
      <RadioGroupItem value="a" aria-label="Form A" />
      <RadioGroupItem value="b" aria-label="Form B" />
      <RadioGroupItem value="c" aria-label="Form C" disabled />
    </RadioGroup>
  </form>;
}
function PointerTargets({ style, theme, mode }) {
  const [changes, setChanges] = React.useState<string[]>([]);
  return <main className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
    style={{ ...theme(mode), padding: 32, height: "100vh", background: "var(--background)" }}>
    <RadioGroup defaultValue="small" name="target" onValueChange={(value: string) => setChanges(old => [...old, value])}>
      {targets.items.map(({ id, width, height }) =>
        <RadioGroupItem key={id} data-testid={id} aria-label={id} value={id}
          disabled={id === "disabled" || id === "button"} readOnly={id === "readonly"}
          {...(id === "button" ? { render: <button type="button" />, nativeButton: true } : {})}
          style={{ width, height }} />)}
    </RadioGroup>
    <output data-testid="changes" hidden>{JSON.stringify(changes)}</output>
  </main>;
}

export function RadioGroups({ style, theme }) {
  const mode = new URLSearchParams(location.search).get("targets");
  if (mode) return <PointerTargets style={style} theme={theme} mode={mode} />;
  return <div style={{ display: "flex", width: 1120, minHeight: 1000 }}>
    {["light", "dark"].map(mode => <section key={mode}
      className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
      style={{ ...theme(mode), width: "50%", padding: 24, background: "var(--background)",
        color: "var(--foreground)", display: "flex", flexDirection: "column", gap: 24 }}>
      <h2 style={{ fontSize: 16, lineHeight: "24px", fontWeight: 500 }}>Radio groups</h2>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 1fr", gap: 24 }}>
        {["normal", "readonly", "disabled", "controlled", "veto", "reentrant"].map(kind =>
          <Selection key={kind} id={`${mode}-${kind}`} kind={kind} log={false} />)}
      </div>
      <DirectionProvider direction="rtl">
        <DirectionState id={`${mode}-direction`} />
        <Selection id={`${mode}-rtl`} kind="rtl" log={false} />
        <DirectionProvider><DirectionState id={`${mode}-nested-direction`} /></DirectionProvider>
      </DirectionProvider>
      <div style={{ display: "flex", gap: 24 }}>
        <RadioGroupItem data-testid={`${mode}-standalone-empty`} value="" aria-label="Standalone empty" />
        <RadioGroupItem data-testid={`${mode}-standalone-other`} value="other" aria-label="Standalone other" />
        <RadioGroupItem data-testid={`${mode}-invalid`} value="" aria-label="Invalid" aria-invalid />
      </div>
    </section>)}
    <div style={{ position: "absolute", top: 1040, width: 1100, background: "white", padding: 24 }}>
      <button data-testid="before">Before groups</button>
      {["normal", "readonly", "controlled", "veto", "reentrant", "hidden"].map(kind =>
        <Selection key={kind} id={`test-${kind}`} kind={kind} log />)}
      <DirectionProvider direction="rtl"><Selection id="test-rtl" kind="rtl" log /></DirectionProvider>
      <button data-testid="after">After groups</button>
      <ResetForm id="form" defaultValue="b" />
      <ResetForm id="empty-form" />
    </div>
  </div>;
}
