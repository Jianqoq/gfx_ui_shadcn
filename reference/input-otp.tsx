import * as React from "react"
import { createRoot } from "react-dom/client"
import { flushSync } from "react-dom"
import { InputOTP, InputOTPGroup, InputOTPSeparator, InputOTPSlot } from "./generated/components/input-otp"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")

function Scene() {
  const [value, setValue] = React.useState("")
  const [disabled, setDisabled] = React.useState(false)
  const [readOnly, setReadOnly] = React.useState(false)
  const [invalid, setInvalid] = React.useState(false)
  const [transform, setTransform] = React.useState(false)
  const input = React.useRef<HTMLInputElement>(null)
  const changes = React.useRef<string[]>([])
  const completions = React.useRef<string[]>([])
  const submissions = React.useRef<string[]>([])
  React.useLayoutEffect(() => {
    Object.assign(window, {
      otpFixture: {
        setValue: (text: string) => flushSync(() => setValue(text)),
        setDisabled: (flag: boolean) => flushSync(() => setDisabled(flag)),
        setReadOnly: (flag: boolean) => flushSync(() => setReadOnly(flag)),
        setInvalid: (flag: boolean) => flushSync(() => setInvalid(flag)),
        setTransform: (flag: boolean) => flushSync(() => setTransform(flag)),
        changes: changes.current,
        completions: completions.current,
        submissions: submissions.current,
      },
    })
  }, [])
  return (
    <main style={{ width: 600, height: 240, padding: 24, background: "var(--background)", color: "var(--foreground)" }}>
      <form onSubmit={(event) => {
        event.preventDefault()
        submissions.current.push(String(new FormData(event.currentTarget).get("otp") ?? ""))
      }} style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 20 }}>
        <InputOTP
          ref={input}
          aria-label="Verification code"
          name="otp"
          required
          disabled={disabled}
          readOnly={readOnly}
          aria-invalid={invalid || undefined}
          value={value}
          maxLength={6}
          pattern="^[0-9]*$"
          placeholder="Six-digit code"
          pasteTransformer={transform ? (text) => text.replaceAll("-", "") : undefined}
          onChange={(text) => {
            changes.current.push(text)
            setValue(text)
          }}
          onComplete={(text) => completions.current.push(text)}
        >
          <InputOTPGroup>
            {[0, 1, 2].map((index) => <InputOTPSlot key={index} index={index} aria-invalid={invalid || undefined} />)}
          </InputOTPGroup>
          <InputOTPSeparator />
          <InputOTPGroup>
            {[3, 4, 5].map((index) => <InputOTPSlot key={index} index={index} />)}
          </InputOTPGroup>
        </InputOTP>
        <button type="button" id="outside">Outside</button>
      </form>
    </main>
  )
}
createRoot(document.getElementById("root")!).render(<Scene />)
