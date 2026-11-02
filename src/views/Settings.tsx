import { useEffect, useState, type ReactNode } from "react";
import {
  Check,
  Copy,
  ExternalLink,
  Flame,
  Info,
  Plug,
  RotateCcw,
  SlidersHorizontal,
} from "lucide-react";

import { api } from "../api";
import { fill, dict } from "../i18n";
import type { Settings, Snapshot, TaskLevel } from "../types";
import { PercentLabel, Stepper, Switch } from "../ui";

type Tab = "general" | "guard" | "connect" | "about";

const LEVELS: TaskLevel[] = ["background", "screen", "interactive"];

function Detail({ error, fallback }: { error: unknown; fallback: string }) {
  if (
    typeof error === "object" &&
    error !== null &&
    "message" in error &&
    typeof (error as { message: unknown }).message === "string"
  ) {
    return <span>{(error as { message: string }).message}</span>;
  }
  return <span>{fallback}</span>;
}

function Row({
  title,
  desc,
  control,
}: {
  title: string;
  desc: string;
  control: ReactNode;
}) {
  return (
    <div className="setting-row">
      <div className="setting-row__main">
        <div className="setting-row__title">{title}</div>
        <div className="setting-row__desc">{desc}</div>
      </div>
      <div className="setting-row__control">{control}</div>
    </div>
  );
}

function InfoRow({
  label,
  value,
  copied,
  onCopy,
  copyLabel,
}: {
  label: string;
  value: string;
  copied?: boolean;
  onCopy?: () => void;
  copyLabel?: string;
}) {
  return (
    <div className="info-row">
      <div className="info-row__label">{label}</div>
      <div className="info-row__value mono">{value}</div>
      {onCopy ? (
        <button className="copy-btn" type="button" onClick={onCopy}>
          {copied ? <Check /> : <Copy />}
          {copyLabel}
        </button>
      ) : null}
    </div>
  );
}

export function SettingsView({ snapshot }: { snapshot: Snapshot }) {
  const lang = snapshot.language;
  const t = dict(lang);
  const [tab, setTab] = useState<Tab>("guard");
  const [settings, setSettings] = useState<Settings>(snapshot.settings);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [upToDate, setUpToDate] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [updateError, setUpdateError] = useState<unknown>(null);

  const levelCopy: Record<TaskLevel, { title: string; desc: string }> = {
    background: { title: t.levelBackground, desc: t.levelBackgroundDesc },
    screen: { title: t.levelScreen, desc: t.levelScreenDesc },
    interactive: { title: t.levelInteractive, desc: t.levelInteractiveDesc },
  };

  const settingsKey = JSON.stringify(snapshot.settings);
  useEffect(() => {
    setSettings(snapshot.settings);
  }, [settingsKey]);

  const config = JSON.stringify(
    {
      mcpServers: {
        vigil: { command: snapshot.runtime.bridgePath },
      },
    },
    null,
    2,
  );

  async function patch(next: Partial<Settings>) {
    const merged = { ...settings, ...next };
    setSettings(merged);
    setError(null);
    try {
      const saved = await api.updateSettings(merged);
      setSettings(saved);
    } catch {
      setError(t.errorGeneric);
      setSettings(snapshot.settings);
    }
  }

  async function copy(value: string, key: string) {
    try {
      await api.copyText(value);
      setCopied(key);
      window.setTimeout(() => {
        setCopied((current) => (current === key ? null : current));
      }, 1600);
    } catch {
      setError(t.errorGeneric);
    }
  }

  async function check() {
    setChecking(true);
    setUpToDate(false);
    setUpdateError(null);
    try {
      const result = await api.checkUpdate();
      setUpToDate(result === null);
    } catch (caught) {
      setUpdateError(caught);
    } finally {
      setChecking(false);
    }
  }

  async function install() {
    setInstalling(true);
    setUpdateError(null);
    try {
      await api.installUpdate();
    } catch (caught) {
      setUpdateError(caught);
      setInstalling(false);
    }
  }

  async function reset() {
    setError(null);
    try {
      const defaults = await api.resetSettings();
      setSettings(defaults);
    } catch {
      setError(t.errorGeneric);
    }
  }

  const nav: { id: Tab; label: string; icon: ReactNode }[] = [
    { id: "general", label: t.settingsNavGeneral, icon: <SlidersHorizontal /> },
    { id: "guard", label: t.settingsNavGuard, icon: <Flame /> },
    { id: "connect", label: t.settingsNavConnect, icon: <Plug /> },
    { id: "about", label: t.settingsNavAbout, icon: <Info /> },
  ];

  return (
    <div className="window-shell">
      <div className="settings">
        <aside className="settings__sidebar" data-tauri-drag-region>
          <div className="settings__brand" data-tauri-drag-region>
            <div className="settings__brand-mark" aria-hidden="true">
              <Flame />
            </div>
            <div>
              <div className="settings__brand-name">{t.brand}</div>
              <div className="settings__brand-sub">{t.brandEn}</div>
            </div>
          </div>

          <nav className="settings-nav" aria-label={t.settingsTitle}>
            {nav.map((item) => (
              <button
                key={item.id}
                className={`settings-nav__item${
                  tab === item.id ? " settings-nav__item--active" : ""
                }`}
                type="button"
                onClick={() => setTab(item.id)}
              >
                {item.icon}
                {item.label}
              </button>
            ))}
          </nav>

          <div className="settings__version" data-tauri-drag-region>
            v{snapshot.version} · MIT
          </div>
        </aside>

        <section className="settings__content">
          <div className="settings__scroll">
            {tab === "general" && (
              <>
                <div className="settings__header">
                  <div>
                    <div className="settings__title">
                      {t.settingsGeneralTitle}
                    </div>
                    <div className="settings__desc">{t.settingsGeneralDesc}</div>
                  </div>
                </div>

                <div className="settings-group">
                  <div className="settings-group__title">
                    {t.settingsGroupGeneral}
                  </div>
                  <Row
                    title={t.settingsLanguageTitle}
                    desc={t.settingsLanguageDesc}
                    control={
                      <select
                        className="select"
                        value={settings.language}
                        onChange={(event) => {
                          void patch({
                            language: event.target
                              .value as Settings["language"],
                          });
                        }}
                      >
                        <option value="system">{t.languageSystem}</option>
                        <option value="zh">{t.languageZh}</option>
                        <option value="en">{t.languageEn}</option>
                      </select>
                    }
                  />
                  <Row
                    title={t.settingsLaunchTitle}
                    desc={t.settingsLaunchDesc}
                    control={
                      <Switch
                        checked={settings.launchAtLogin}
                        label={t.settingsLaunchTitle}
                        onChange={(value) => {
                          void patch({ launchAtLogin: value });
                        }}
                      />
                    }
                  />
                  <Row
                    title={t.settingsNotificationsTitle}
                    desc={t.settingsNotificationsDesc}
                    control={
                      <Switch
                        checked={settings.notifications}
                        label={t.settingsNotificationsTitle}
                        onChange={(value) => {
                          void patch({ notifications: value });
                        }}
                      />
                    }
                  />
                  <Row
                    title={t.settingsAutoUpdateTitle}
                    desc={t.settingsAutoUpdateDesc}
                    control={
                      <Switch
                        checked={settings.autoCheckUpdates}
                        label={t.settingsAutoUpdateTitle}
                        onChange={(value) => {
                          void patch({ autoCheckUpdates: value });
                        }}
                      />
                    }
                  />
                </div>
              </>
            )}

            {tab === "guard" && (
              <>
                <div className="settings__header">
                  <div>
                    <div className="settings__title">{t.settingsGuardTitle}</div>
                    <div className="settings__desc">{t.settingsGuardDesc}</div>
                  </div>
                </div>

                <div className="settings-group">
                  <div className="settings-group__title">
                    {t.settingsGroupDuration}
                  </div>
                  <Row
                    title={t.settingsDurationTitle}
                    desc={t.settingsDurationDesc}
                    control={
                      <Stepper
                        value={settings.maxDurationHours}
                        min={1}
                        max={24}
                        label={t.settingsDurationTitle}
                        format={(value) => fill(t.hoursValue, { hours: value })}
                        onChange={(value) => {
                          void patch({ maxDurationHours: value });
                        }}
                      />
                    }
                  />
                  <Row
                    title={t.settingsLevelTitle}
                    desc={t.settingsLevelDesc}
                    control={null}
                  />
                  {LEVELS.map((level) => (
                    <Row
                      key={level}
                      title={levelCopy[level].title}
                      desc={levelCopy[level].desc}
                      control={
                        <input
                          type="radio"
                          className="setting-radio"
                          name="default-task-level"
                          checked={settings.defaultTaskLevel === level}
                          aria-label={levelCopy[level].title}
                          onChange={() => {
                            void patch({ defaultTaskLevel: level });
                          }}
                        />
                      }
                    />
                  ))}
                  <Row
                    title={t.settingsLockReleaseTitle}
                    desc={t.settingsLockReleaseDesc}
                    control={
                      <Switch
                        checked={settings.releaseOnLock}
                        label={t.settingsLockReleaseTitle}
                        onChange={(value) => {
                          void patch({ releaseOnLock: value });
                        }}
                      />
                    }
                  />
                </div>

                <div className="settings-group">
                  <div className="settings-group__title">
                    {t.settingsGroupBattery}
                  </div>
                  <Row
                    title={t.settingsBatteryTitle}
                    desc={t.settingsBatteryDesc}
                    control={
                      <Switch
                        checked={settings.lowBatteryProtection}
                        label={t.settingsBatteryTitle}
                        onChange={(value) => {
                          void patch({ lowBatteryProtection: value });
                        }}
                      />
                    }
                  />
                  <Row
                    title={t.settingsThresholdTitle}
                    desc={t.settingsThresholdDesc}
                    control={
                      <Stepper
                        value={settings.lowBatteryThreshold}
                        min={5}
                        max={50}
                        step={5}
                        label={t.settingsThresholdTitle}
                        disabled={!settings.lowBatteryProtection}
                        format={(value) => PercentLabel(value, lang)}
                        onChange={(value) => {
                          void patch({ lowBatteryThreshold: value });
                        }}
                      />
                    }
                  />
                </div>

                <div className="settings-group">
                  <div className="settings-group__title">
                    {t.settingsGroupScreensaver}
                  </div>
                  <Row
                    title={t.settingsAutoScreensaverTitle}
                    desc={t.settingsAutoScreensaverDesc}
                    control={
                      <Switch
                        checked={settings.autoScreensaver}
                        label={t.settingsAutoScreensaverTitle}
                        onChange={(value) => {
                          void patch({ autoScreensaver: value });
                        }}
                      />
                    }
                  />
                  <Row
                    title={t.settingsScreensaverIdleTitle}
                    desc={t.settingsScreensaverIdleDesc}
                    control={
                      <Stepper
                        value={settings.screensaverIdleMinutes}
                        min={1}
                        max={60}
                        label={t.settingsScreensaverIdleTitle}
                        disabled={!settings.autoScreensaver}
                        format={(value) =>
                          fill(t.minutesValue, { minutes: value })
                        }
                        onChange={(value) => {
                          void patch({ screensaverIdleMinutes: value });
                        }}
                      />
                    }
                  />
                </div>
              </>
            )}

            {tab === "connect" && (
              <>
                <div className="settings__header">
                  <div>
                    <div className="settings__title">
                      {t.settingsConnectTitle}
                    </div>
                    <div className="settings__desc">{t.settingsConnectDesc}</div>
                  </div>
                  <button
                    className="btn btn--sm btn--secondary"
                    type="button"
                    onClick={() => {
                      void api.openOnboarding();
                    }}
                  >
                    {t.settingsOpenGuide}
                  </button>
                </div>

                <div className="settings-group">
                  <div className="settings-group__title">
                    {t.settingsMcpConfig}
                  </div>
                  <div className="config-block">
                    <pre>{config}</pre>
                    <button
                      className="btn btn--sm btn--secondary config-block__copy"
                      type="button"
                      onClick={() => {
                        void copy(config, "config");
                      }}
                    >
                      {copied === "config" ? <Check /> : <Copy />}
                      {copied === "config" ? t.copied : t.copy}
                    </button>
                  </div>
                </div>

                <div className="settings-group">
                  <InfoRow
                    label={t.settingsPortLabel}
                    value={`127.0.0.1:${snapshot.runtime.port}`}
                  />
                  <InfoRow
                    label={t.settingsBridgeLabel}
                    value={snapshot.runtime.bridgePath}
                    copyLabel={copied === "bridge" ? t.copied : t.copy}
                    copied={copied === "bridge"}
                    onCopy={() => {
                      void copy(snapshot.runtime.bridgePath, "bridge");
                    }}
                  />
                  <InfoRow
                    label={t.settingsConfigLabel}
                    value={snapshot.runtime.configPath}
                    copyLabel={copied === "configPath" ? t.copied : t.copy}
                    copied={copied === "configPath"}
                    onCopy={() => {
                      void copy(snapshot.runtime.configPath, "configPath");
                    }}
                  />
                  <InfoRow
                    label={t.settingsDataLabel}
                    value={snapshot.runtime.dataDir}
                  />
                </div>
              </>
            )}

            {tab === "about" && (
              <>
                <div className="settings__header">
                  <div>
                    <div className="settings__title">{t.settingsAboutTitle}</div>
                    <div className="settings__desc">{t.settingsAboutDesc}</div>
                  </div>
                </div>

                <div className="settings-group">
                  <div className="about-card">
                    <div className="about-card__mark" aria-hidden="true">
                      <Flame />
                    </div>
                    <div>
                      <div className="about-card__name">
                        {t.brand}
                        <span>{t.brandEn}</span>
                      </div>
                      <div className="about-card__version">
                        v{snapshot.version}
                      </div>
                    </div>
                  </div>

                  <Row
                    title={t.settingsVersionLabel}
                    desc={snapshot.update ? fill(t.updateTitle, {
                      version: snapshot.update.version,
                    }) : t.settingsAboutDesc}
                    control={
                      <div className="setting-row__control">
                        {snapshot.update ? (
                          <button
                            className="btn btn--sm btn--primary"
                            type="button"
                            disabled={installing}
                            onClick={() => {
                              void install();
                            }}
                          >
                            {installing
                              ? t.settingsInstalling
                              : t.settingsInstallUpdate}
                          </button>
                        ) : (
                          <button
                            className="btn btn--sm btn--secondary"
                            type="button"
                            disabled={checking}
                            onClick={() => {
                              void check();
                            }}
                          >
                            {checking
                              ? t.settingsChecking
                              : t.settingsCheckUpdate}
                          </button>
                        )}
                      </div>
                    }
                  />
                  {upToDate && (
                    <div className="inline-note">{t.settingsUpToDate}</div>
                  )}
                  {updateError !== null && (
                    <div className="inline-error">
                      <Detail error={updateError} fallback={t.errorGeneric} />
                    </div>
                  )}

                  <Row
                    title="GitHub"
                    desc="github.com/vigilwick/vigilwick"
                    control={
                      <button
                        className="btn btn--sm btn--secondary"
                        type="button"
                        onClick={() => {
                          void api.openExternal(
                            "https://github.com/vigilwick/vigilwick",
                          );
                        }}
                      >
                        <ExternalLink />
                        GitHub
                      </button>
                    }
                  />
                  <Row
                    title={t.settingsQuit}
                    desc="Vigil"
                    control={
                      <button
                        className="btn btn--sm btn--danger"
                        type="button"
                        onClick={() => {
                          void api.openQuit();
                        }}
                      >
                        {t.settingsQuit}
                      </button>
                    }
                  />
                </div>
              </>
            )}

            {error && <div className="inline-error">{error}</div>}
          </div>

          <div className="settings__footer">
            <div className="settings__footer-note">{t.settingsFooterNote}</div>
            <div className="settings__footer-actions">
              <button
                className="btn btn--secondary"
                type="button"
                onClick={() => {
                  void reset();
                }}
              >
                <RotateCcw />
                {t.settingsReset}
              </button>
              <button
                className="btn btn--primary"
                type="button"
                onClick={() => {
                  void api.closeSelf();
                }}
              >
                {t.settingsDone}
              </button>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
