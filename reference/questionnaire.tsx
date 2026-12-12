import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDescription,
  QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
  QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
  QuestionnaireSkip, QuestionnaireSubmit, QuestionnaireTitle,
} from "./generated/components/questionnaire"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
document.documentElement.classList.add("style-" + style)
if (mode === "dark") document.documentElement.classList.add("dark")
for (const [key, value] of Object.entries(THEMES.find(theme => theme.name === "neutral")!.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value)
}

const items = [
  { name: "execution", required: true, choices: [{ value: "market" }, { value: "limit" }, { value: "stop", disabled: true }] },
  { name: "sizing", choices: [{ value: "fixed" }, { value: "risk" }] },
  { name: "notes", required: true },
]
function Scene() {
  const [submitted, setSubmitted] = React.useState<[string, FormDataEntryValue][]>([])
  return <main style={{ padding: 24 }}>
    <Questionnaire data-testid="questionnaire" style={{ maxWidth: 560 }}
      shortcuts="letters" items={items} noValidate={false} onSubmit={event => {
        event.preventDefault()
        setSubmitted(Array.from(new FormData(event.currentTarget).entries()))
      }}>
      <QuestionnaireProgress data-testid="progress" />
      <QuestionnaireItem data-testid="execution" name="execution" required>
        <QuestionnaireTitle data-testid="execution-title">Order execution</QuestionnaireTitle>
        <QuestionnaireDescription data-testid="execution-description">Choose how the order is filled.</QuestionnaireDescription>
        <QuestionnaireChoices data-testid="execution-choices">
          <QuestionnaireChoice data-testid="market" value="market">Market
            <QuestionnaireChoiceDescription>Execute at the next available price.</QuestionnaireChoiceDescription>
          </QuestionnaireChoice>
          <QuestionnaireChoice data-testid="limit" value="limit">Limit</QuestionnaireChoice>
          <QuestionnaireChoice data-testid="stop" value="stop" disabled>Stop</QuestionnaireChoice>
        </QuestionnaireChoices>
        <QuestionnaireInput data-testid="other" type="email" aria-label="Broker email" placeholder="Broker email" />
        <QuestionnaireError data-testid="execution-error" />
      </QuestionnaireItem>
      <QuestionnaireItem data-testid="sizing" name="sizing" multiple>
        <QuestionnaireTitle data-testid="sizing-title">Position sizing</QuestionnaireTitle>
        <QuestionnaireChoices data-testid="sizing-choices">
          <QuestionnaireChoice data-testid="fixed" value="fixed">Fixed quantity</QuestionnaireChoice>
          <QuestionnaireChoice data-testid="risk" value="risk">Risk budget</QuestionnaireChoice>
        </QuestionnaireChoices>
        <QuestionnaireError data-testid="sizing-error" />
      </QuestionnaireItem>
      <QuestionnaireItem data-testid="notes" name="notes" required>
        <QuestionnaireTitle data-testid="notes-title">Trading notes</QuestionnaireTitle>
        <QuestionnaireInput data-testid="note" aria-label="Your rationale" placeholder="Your rationale" />
        <QuestionnaireError data-testid="notes-error" />
      </QuestionnaireItem>
      <QuestionnaireActions data-testid="actions">
        <QuestionnairePrevious data-testid="previous" />
        <QuestionnaireSkip data-testid="skip" />
        <QuestionnaireNext data-testid="next" />
        <QuestionnaireSubmit data-testid="submit" />
      </QuestionnaireActions>
    </Questionnaire>
    <output data-testid="submitted" hidden>{JSON.stringify(submitted)}</output>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
