import { Battery, BatteryCharging, Flame, Hand, Terminal } from "lucide-react";

import { api } from "../api";
import { formatClock, formatDuration, formatTime, secondsLeft } from "../format";
import { useEscape, useNow } from "../hooks";
import { dict, fill, type Dict, type Lang } from "../i18n";
import type { LeaseView, Snapshot, TaskLevel } from "../types";

function levelText(t: Dict, level: TaskLevel): string {
  switch (level) {
    case "background":
      return t.levelBackground;
    case "screen":
      return t.levelScreen;
    case "interactive":
      return t.levelInteractive;
  }
}

function screensaverPower(t: Dict, snapshot: Snapshot): string {
  const battery = snapshot.battery;
  if (!battery.present) {
    return t.screensaverPowerNone;
  }
  if (battery.percent === null) {
    return t.screensaverPowerUnknown;
  }
  if (battery.charging) {
    return t.screensaverPowerCharging;
  }
  return fill(t.screensaverPowerBattery, { percent: battery.percent });
}

function ScreensaverTask({
  lease,
  lang,
  elapsed,
}: {
  lease: LeaseView;
  lang: Lang;
  elapsed: number;
}) {
  const t = dict(lang);
  const manual = lease.kind === "manual";
  const title = manual ? t.manualTitle : lease.label?.trim() || lease.clientName;
  const subtitle = manual
    ? t.manualSubtitle
    : `${lease.clientName}${
        lease.clientVersion ? ` · ${lease.clientVersion}` : ""
      }`;
  const remaining = secondsLeft(lease.remainingSeconds, elapsed);
  const running = formatDuration(
    Math.max(0, Date.now() - Date.parse(lease.startedAt)) / 1000,
    lang,
  );
  const ratio =
    lease.maxDurationSeconds > 0
      ? Math.min(1, Math.max(0, remaining / lease.maxDurationSeconds))
      : null;

  return (
    <li
      className={`screensaver-task${manual ? " screensaver-task--manual" : ""}`}
    >
      <div className="screensaver-task__icon" aria-hidden="true">
        {manual ? <Hand /> : <Terminal />}
      </div>
      <div className="screensaver-task__main">
        <div className="screensaver-task__title">{title}</div>
        <div className="screensaver-task__meta">
          <span>{subtitle}</span>
          <span className="screensaver-task__dot" />
          <span className="screensaver-task__level">
            {levelText(t, lease.level)}
          </span>
          <span className="screensaver-task__dot" />
          <span>{fill(t.screensaverStarted, { time: formatTime(lease.startedAt, lang) })}</span>
          <span className="screensaver-task__dot" />
          <span>{fill(t.screensaverElapsed, { duration: running })}</span>
        </div>
        {ratio !== null ? (
          <div className="screensaver-task__bar" aria-hidden="true">
            <span style={{ width: `${ratio * 100}%` }} />
          </div>
        ) : null}
      </div>
      <div className="screensaver-task__time">
        <strong>{formatClock(remaining)}</strong>
        <span>{t.screensaverRemaining}</span>
      </div>
    </li>
  );
}

export function ScreensaverView({
  snapshot,
  receivedAt,
}: {
  snapshot: Snapshot;
  receivedAt: number;
}) {
  const lang = snapshot.language;
  const t = dict(lang);
  const now = useNow();
  const elapsed = Math.max(0, (now - receivedAt) / 1000);
  useEscape(() => {
    void api.closeScreensaver();
  });

  const tasks: LeaseView[] = snapshot.manual
    ? [...snapshot.tasks, snapshot.manual]
    : snapshot.tasks;
  const active = snapshot.activeCount > 0;
  const statusLabel =
    snapshot.status === "guarding"
      ? t.guarding
      : snapshot.status === "paused"
        ? t.paused
        : t.idle;
  const statusClass =
    snapshot.status === "guarding"
      ? " screensaver__status--guarding"
      : snapshot.status === "paused"
        ? " screensaver__status--paused"
        : " screensaver__status--idle";

  const locale = lang === "zh" ? "zh-CN" : "en-US";
  const clock = new Date(now);
  const time = clock.toLocaleTimeString(locale, {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  const seconds = clock.getSeconds().toString().padStart(2, "0");
  const date = clock.toLocaleDateString(locale, {
    weekday: "long",
    month: "long",
    day: "numeric",
  });

  const level = snapshot.effectiveLevel;
  const displayText =
    level === null || level === "background"
      ? t.screenRest
      : level === "interactive"
        ? t.screenUnlocked
        : t.screenOn;
  const battery = snapshot.battery;

  return (
    <main className="screensaver" aria-label={t.screensaverTitle}>
      <header className="screensaver__top">
        <div className="screensaver__brand">
          <div className="screensaver__mark" aria-hidden="true">
            <Flame />
          </div>
          <div className="screensaver__brand-text">
            <div className="screensaver__name">
              {t.brand}
              <span>{t.brandEn}</span>
            </div>
            <div className={`screensaver__status${statusClass}`}>
              <span className="dot" />
              {statusLabel}
              <span className="screensaver__eyebrow">· {t.screensaverTitle}</span>
            </div>
          </div>
        </div>
        <div className="screensaver__clock">
          <div className="screensaver__date">{date}</div>
          <div className="screensaver__time">
            {time}
            <span>{seconds}</span>
          </div>
        </div>
      </header>

      <section className="screensaver__body">
        {active ? (
          <>
            <div className="screensaver__section">
              <span>{t.screensaverTasks}</span>
              <span>{snapshot.activeCount}</span>
            </div>
            <ul className="screensaver__tasks">
              {tasks.map((lease) => (
                <ScreensaverTask
                  key={lease.id}
                  lease={lease}
                  lang={lang}
                  elapsed={elapsed}
                />
              ))}
            </ul>
          </>
        ) : (
          <div className="screensaver__empty">
            <div className="screensaver__flame" aria-hidden="true">
              <Flame />
            </div>
            <div className="screensaver__empty-title">
              {snapshot.status === "paused" ? t.paused : t.screensaverIdleTitle}
            </div>
            <div className="screensaver__empty-text">{t.screensaverIdleText}</div>
          </div>
        )}
      </section>

      <footer className="screensaver__bottom">
        <div className="screensaver__power">
          {battery.charging ? <BatteryCharging /> : <Battery />}
          <span>{screensaverPower(t, snapshot)}</span>
          <span className="screensaver__divider" aria-hidden="true" />
          <span>{displayText}</span>
        </div>
        <div className="screensaver__exit">
          <kbd>Esc</kbd>
          <span>{t.screensaverExit}</span>
        </div>
      </footer>
    </main>
  );
}

export function ScreensaverDim({ snapshot }: { snapshot: Snapshot }) {
  const lang = snapshot.language;
  const t = dict(lang);
  useEscape(() => {
    void api.closeScreensaver();
  });

  return (
    <main className="screensaver screensaver--dim" aria-label={t.screensaverTitle}>
      <div className="screensaver-dim__wrap">
        <div className="screensaver-dim__mark" aria-hidden="true">
          <Flame />
        </div>
        <div className="screensaver-dim__text">{t.brandEn}</div>
        <div className="screensaver-dim__count">
          {snapshot.activeCount > 0
            ? fill(t.screensaverDimTasks, { count: snapshot.activeCount })
            : t.screensaverDimIdle}
        </div>
      </div>
      <div className="screensaver-dim__hint">
        <kbd>Esc</kbd>
        <span>{t.screensaverExit}</span>
      </div>
    </main>
  );
}
