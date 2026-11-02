import { useSnapshot } from "./hooks";
import { LoadingScreen } from "./ui";
import type { Lang } from "./i18n";
import { ConfirmView } from "./views/Confirm";
import { OnboardingView } from "./views/Onboarding";
import { Popover } from "./views/Popover";
import { ScreensaverDim, ScreensaverView } from "./views/Screensaver";
import { SettingsView } from "./views/Settings";

function fallbackLang(): Lang {
  return navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en";
}

export function App({ label }: { label: string }) {
  const { state, refresh } = useSnapshot();

  if (!state) {
    return <LoadingScreen lang={fallbackLang()} />;
  }

  const { snapshot } = state;

  if (label.startsWith("screensaver-dim")) {
    return <ScreensaverDim snapshot={snapshot} />;
  }

  switch (label) {
    case "screensaver-main":
      return (
        <ScreensaverView snapshot={snapshot} receivedAt={state.receivedAt} />
      );
    case "settings":
      return <SettingsView snapshot={snapshot} />;
    case "onboarding":
      return <OnboardingView snapshot={snapshot} refresh={refresh} />;
    case "quit":
      return <ConfirmView snapshot={snapshot} kind="quit" />;
    case "release":
      return <ConfirmView snapshot={snapshot} kind="release" />;
    default:
      return <Popover snapshot={snapshot} receivedAt={state.receivedAt} />;
  }
}
