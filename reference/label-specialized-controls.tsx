import {createRoot} from "react-dom/client";
import {InputOTP, InputOTPGroup, InputOTPSlot} from "./generated/components/input-otp";
import {Label} from "./generated/components/label";
import {RadioGroup, RadioGroupItem} from "./generated/components/radio-group";
import {Slider} from "./generated/components/slider";
import {THEMES} from "../upstream/themes";
import "./generated/reference.css";

const query = new URLSearchParams(location.search);
const style = query.get("style") ?? "nova";
const mode = query.get("mode") ?? "light";
const vars = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode];
const theme = Object.fromEntries(Object.entries(vars).map(([key, value]) => ["--" + key, value]));
const changes: Record<string, number> = {};
Object.assign(window, {specializedLabelChanges: changes});

function row(id: string, implicit: boolean, kind: string, control: React.ReactNode) {
  const text = <span data-caption className="shrink-0 whitespace-nowrap">{id}</span>;
  return <div data-row={id} data-kind={kind} className="flex items-center gap-2">
    {implicit ? <Label>{text}{control}</Label> : <>
      <Label htmlFor={id}>{text}</Label>{control}
    </>}
  </div>;
}

function radio(id: string, implicit = false, disabled = false, readOnly = false, nativeButton = false) {
  return row(id, implicit, "radio",
    <RadioGroup defaultValue="second" className="flex items-center gap-2"
      onValueChange={() => { changes[id] = (changes[id] ?? 0) + 1; }}>
      <RadioGroupItem id={id} value="first" disabled={disabled} readOnly={readOnly}
        nativeButton={nativeButton} render={nativeButton ? <button /> : undefined} />
      <RadioGroupItem value="second" aria-label="Second option" />
    </RadioGroup>);
}

function range(id: string, implicit: boolean) {
  return row(id, implicit, "range", <Slider id={id} style={{width:176, flexShrink:0}} defaultValue={[25, 80]} />);
}

function otp(id: string, implicit: boolean) {
  return row(id, implicit, "otp", <InputOTP id={id} maxLength={4}>
    <InputOTPGroup>{Array.from({length: 4}, (_, index) =>
      <InputOTPSlot key={index} index={index} />)}</InputOTPGroup>
  </InputOTP>);
}

createRoot(document.getElementById("root")!).render(
  <main className={"style-" + style + (mode === "dark" ? " dark" : "") + " flex flex-col gap-3"}
    style={{...theme, width:560, height:470, padding:24, background:"var(--background)", color:"var(--foreground)"}}>
    {radio("radio-explicit")}
    {radio("radio-implicit", true)}
    {radio("radio-disabled", false, true)}
    {radio("radio-readonly", false, false, true)}
    {radio("radio-native", false, false, false, true)}
    {range("range-explicit", false)}
    {range("range-implicit", true)}
    {otp("otp-explicit", false)}
    {otp("otp-implicit", true)}
  </main>
);
