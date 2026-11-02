import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import type { CommandError, Settings, Snapshot } from "./types";

export const api = {
  snapshot: () => invoke<Snapshot>("snapshot"),
  refreshBattery: () => invoke<void>("refresh_battery"),
  beginManualLamp: (force = false) => invoke<void>("begin_manual_lamp", { force }),
  extinguishManualLamp: () => invoke<void>("extinguish_manual_lamp"),
  releaseLease: (id: string) => invoke<void>("release_lease", { id }),
  releaseAll: () => invoke<number>("release_all"),
  updateSettings: (settings: Settings) =>
    invoke<Settings>("update_settings", { settings }),
  resetSettings: () => invoke<Settings>("reset_settings"),
  completeOnboarding: () => invoke<void>("complete_onboarding"),
  dismissInterruption: () => invoke<void>("dismiss_interruption"),
  copyText: (text: string) => invoke<void>("copy_text", { text }),
  openSettings: () => invoke<void>("open_settings"),
  openOnboarding: () => invoke<void>("open_onboarding"),
  openReleaseConfirm: () => invoke<void>("open_release_confirm"),
  openPopover: () => invoke<void>("open_popover"),
  openQuit: () => invoke<void>("open_quit"),
  closePopover: () => invoke<void>("close_popover"),
  closeScreensaver: () => invoke<void>("close_screensaver"),
  closeSelf: () => invoke<void>("close_self"),
  resizeSelf: (height: number) => invoke<void>("resize_self", { height }),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  checkUpdate: () => invoke<Snapshot["update"]>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  quitConfirm: () => invoke<void>("quit_confirm"),
};

export function onStateChanged(handler: (snapshot: Snapshot) => void) {
  return listen<Snapshot>("state://changed", (event) => handler(event.payload));
}

export function commandErrorCode(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof (error as CommandError).code === "string"
  ) {
    return (error as CommandError).code;
  }
  return "UNKNOWN";
}
