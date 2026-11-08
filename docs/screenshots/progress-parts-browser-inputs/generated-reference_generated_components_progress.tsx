import * as nova from "../nova/progress";
import * as vega from "../vega/progress";
export const Progress = new URLSearchParams(location.search).get("style")==="vega" ? vega.Progress : nova.Progress;
export const ProgressIndicator = new URLSearchParams(location.search).get("style")==="vega" ? vega.ProgressIndicator : nova.ProgressIndicator;
export const ProgressLabel = new URLSearchParams(location.search).get("style")==="vega" ? vega.ProgressLabel : nova.ProgressLabel;
export const ProgressTrack = new URLSearchParams(location.search).get("style")==="vega" ? vega.ProgressTrack : nova.ProgressTrack;
export const ProgressValue = new URLSearchParams(location.search).get("style")==="vega" ? vega.ProgressValue : nova.ProgressValue;
