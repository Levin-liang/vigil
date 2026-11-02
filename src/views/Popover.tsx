import { useState } from "react";
import {
  ArrowRight,
  Battery,
  BatteryCharging,
  BatteryWarning,
  Download,
  Flame,
  Hand,
  Lock,
  Settings2,
  Terminal,
  X,
} from "lucide-react";

import { api, commandErrorCode } from "../api";
import { fill, dict, type Dict } from "../i18n";
import { formatClock, formatDuration, formatTime, secondsLeft } from "../format";
import { useAutoHeight, useEscape, useNow } from "../hooks";
import type {
  LeaseView,
  ReleaseReason,
  Snapshot,
} from "../types";
import { Alert, BrandMark } from "../ui";

function reasonText(t: Dict, reason: ReleaseReason): string {
  switch (reason) {
    case "completed":
      return t.releaseCompleted;
    case "sessionClosed":
      return t.releaseSessionClosed;
    case "timeout":
      return t.releaseTimeout;
    case "lowBattery":
      return t.releaseLowBattery;
    case "userRelease":
      return t.releaseUserRelease;
    case "screenLocked":
      return t.releaseScreenLocked;
  }
}

function LeaseRow({
  lease,
  lang,
  elapsed,
  released,
  reason,
  onRelease,
}: {
  lease: LeaseView;
  lang: "zh" | "en";
  elapsed: number;
  released?: boolean;
  reason?: ReleaseReason;
  onRelease?: (id: string) => void;
}) {
  const t = dict(lang);
  const manual = lease.kind === "manual";
  const remaining = secondsLeft(lease.remainingSeconds, elapsed);
  const nearLimit =
    !released &&
    lease.maxDurationSeconds > 0 &&
    remaining * 10 <= lease.maxDurationSeconds;
  const title = manual ? t.manualTitle : lease.label?.trim() || lease.clientName;
  const client = `${lease.clientName}${
    lease.clientVersion ? ` · ${lease.clientVersion}` : ""
  }`;
  const subtitle = released
    ? `${client} · ${reason ? reasonText(t, reason) : t.tagReleased}`
    : manual
      ? t.manualSubtitle
      : client;

  return (
    <li
      className={`lease${manual ? " lease--manual" : ""}${
        released ? " lease--muted" : ""
      }`}
    >
      <div className="lease__icon" aria-hidden="true">
        {manual ? <Hand /> : <Terminal />}
      </div>
      <div className="lease__main">
        <div className="lease__top">
          <div className="lease__title">{title}</div>
          <span
            className={`tag${manual ? " tag--manual" : ""}${
              released ? " tag--warn" : ""
            }`}
          >
            {released ? t.tagReleased : manual ? t.tagManual : t.tagMcp}
          </span>
        </div>
        <div className="lease__sub">
          <span>{subtitle}</span>
        </div>
      </div>
      <div className="lease__right">
        {released ? (
          <div className="lease__time muted">{t.tagReleased}</div>
        ) : (
          <>
            <div
              className={`lease__time${nearLimit ? " lease__time--warn" : ""}`}
            >
              {formatClock(remaining)}
            </div>
            {onRelease ? (
              <button
                className="row-action row-action--danger"
                type="button"
                onClick={() => onRelease(lease.id)}
              >
                {t.endAction}
              </button>
            ) : null}
          </>
        )}
      </div>
    </li>
  );
}

export function Popover({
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
  const rootRef = useAutoHeight<HTMLDivElement>();
  useEscape(() => {
    void api.closePopover();
  });

  const [error, setError] = useState<string | null>(null);
  const [forcePrompt, setForcePrompt] = useState(false);

  const active = snapshot.activeCount > 0;
  const status = snapshot.status;
  const title =
    status === "guarding" ? t.guarding : status === "paused" ? t.paused : t.idle;
  const code =
    status === "guarding"
      ? t.holdingCode
      : status === "paused"
        ? t.pausedCode
        : t.idleCode;
  const pillLabel =
    status === "paused" ? t.pillPaused : status === "guarding" ? t.guarding : t.idle;

  const nearest = snapshot.nearestExpirySeconds;
  const timeLabel =
    status === "guarding"
      ? t.nearestExpiry
      : status === "paused" && snapshot.lastRelease
        ? t.releasedAt
        : t.lastRelease;
  const timeValue =
    status === "guarding" && nearest !== null
      ? formatClock(secondsLeft(nearest, elapsed))
      : snapshot.lastRelease
        ? formatTime(snapshot.lastRelease.at, lang)
        : t.dash;

  const duration = snapshot.guardingSince
    ? formatDuration((now - Date.parse(snapshot.guardingSince)) / 1000, lang)
    : "";

  const threshold = snapshot.settings.lowBatteryThreshold;
  const level = snapshot.effectiveLevel;
  const screenText =
    level === null || level === "background"
      ? t.screenRest
      : level === "interactive"
        ? t.screenUnlocked
        : t.screenOn;
  const battery = snapshot.battery;

  const powerText =
    !battery.present
      ? fill(t.powerNoBattery, { screen: screenText })
      : battery.percent === null
        ? fill(t.powerUnknown, { screen: screenText })
        : battery.charging
          ? fill(t.powerCharging, { screen: screenText })
          : fill(t.powerBattery, {
              percent: battery.percent,
              screen: screenText,
              threshold,
            });

  async function lightLamp(force = false) {
    setError(null);
    try {
      await api.beginManualLamp(force);
      setForcePrompt(false);
    } catch (caught) {
      if (!force && commandErrorCode(caught) === "LOW_BATTERY") {
        setForcePrompt(true);
      } else {
        setError(t.errorGeneric);
      }
    }
  }

  async function release(id: string) {
    setError(null);
    try {
      await api.releaseLease(id);
    } catch {
      setError(t.errorGeneric);
    }
  }

  const warning = snapshot.warning;

  return (
    <section className="popover" ref={rootRef} aria-label={t.brand}>
      <header className="popover__header">
        <div className="brand">
          <BrandMark
            muted={status === "idle"}
            tone={status === "paused" ? "warning" : undefined}
          />
          <div className="brand__text">
            <div className="brand__name">
              {t.brand}
              <span className="brand__name-en">{t.brandEn}</span>
            </div>
            <div className="brand__title">{title}</div>
          </div>
        </div>
        <div className="header__actions">
          <button
            className="icon-btn"
            type="button"
            aria-label={t.settingsAction}
            onClick={() => {
              void api.openSettings();
            }}
          >
            <Settings2 />
          </button>
          <button
            className="icon-btn"
            type="button"
            aria-label={t.close}
            onClick={() => {
              void api.closePopover();
            }}
          >
            <X />
          </button>
        </div>
      </header>

      <div className="status">
        <div className="status__main">
          <div className="status__line">
            <span
              className={`status-pill${
                status === "idle"
                  ? " status-pill--idle"
                  : status === "paused"
                    ? " status-pill--warning"
                    : ""
              }`}
            >
              <span className={`dot${status === "idle" ? " dot--hollow" : ""}`} />
              {pillLabel}
            </span>
            <span className="brand__name-en">{code}</span>
          </div>
          <div className="status__caption">
            <span className="status__count">
              {fill(t.agentsCount, { count: snapshot.mcpTaskCount })}
            </span>
            <span>·</span>
            <span className="status__count">
              {fill(t.manualCount, { count: snapshot.manual ? 1 : 0 })}
            </span>
            <span>·</span>
            {status === "guarding" && snapshot.guardingSince ? (
              <span>{fill(t.holdingFor, { duration })}</span>
            ) : status === "paused" && snapshot.lastRelease ? (
              <span>
                {fill(t.releasedCount, {
                  count: snapshot.lastRelease.tasks.length,
                })}
              </span>
            ) : (
              <span>{t.systemMaySleep}</span>
            )}
          </div>
        </div>
        <div className="status__time">
          <div className="status__time-label">{timeLabel}</div>
          <div className="status__time-value">{timeValue}</div>
        </div>
      </div>

      {(warning === "lowBattery" || snapshot.lowBatteryBlocked) && (
        <Alert
          tone="warning"
          icon={<BatteryWarning />}
          title={
            battery.percent === null
              ? fill(t.lowBatteryUnknownTitle, { threshold })
              : fill(t.lowBatteryTitle, {
                  percent: battery.percent,
                  threshold,
                })
          }
          text={t.lowBatteryText}
          action={{
            label: t.adjustThreshold,
            onClick: () => {
              void api.openSettings();
            },
          }}
        />
      )}

      {warning === "screenLocked" && (
        <Alert
          tone="info"
          icon={<Lock />}
          title={t.screenLockedTitle}
          text={t.screenLockedText}
          action={{
            label: t.settingsAction,
            onClick: () => {
              void api.openSettings();
            },
          }}
        />
      )}

      {warning === "nearLimit" && nearest !== null && (
        <Alert
          tone="warning"
          icon={<Flame />}
          title={t.nearLimitTitle}
          text={fill(t.nearLimitText, {
            time: formatClock(secondsLeft(nearest, elapsed)),
          })}
          action={{
            label: t.settingsAction,
            onClick: () => {
              void api.openSettings();
            },
          }}
        />
      )}

      {warning === "updateAvailable" && snapshot.update && (
        <Alert
          tone="info"
          icon={<Download />}
          title={fill(t.updateTitle, { version: snapshot.update.version })}
          text={t.updateText}
          action={{
            label: t.updateAction,
            onClick: () => {
              void api.openSettings();
            },
          }}
        />
      )}

      {warning === "interrupted" && snapshot.lastInterruption && (
        <Alert
          tone="warning"
          icon={<Flame />}
          title={t.interruptedTitle}
          text={fill(t.interruptedText, {
            count: snapshot.lastInterruption.taskCount,
          })}
          action={{
            label: t.dismiss,
            onClick: () => {
              void api.dismissInterruption();
            },
          }}
        />
      )}

      <div className="popover__body scroll-fade">
        {forcePrompt && (
          <div className="force-confirm">
            <div className="force-confirm__title">{t.lowBatteryConfirmTitle}</div>
            <div className="force-confirm__text">
              {fill(t.lowBatteryConfirmText, { threshold })}
            </div>
            <div className="force-confirm__actions">
              <button
                className="btn btn--sm btn--secondary"
                type="button"
                onClick={() => setForcePrompt(false)}
              >
                {t.cancel}
              </button>
              <button
                className="btn btn--sm btn--primary"
                type="button"
                onClick={() => {
                  void lightLamp(true);
                }}
              >
                {t.forceLight}
              </button>
            </div>
          </div>
        )}

        {snapshot.lowBatteryOverride && active && (
          <div className="override-note">{t.overrideNote}</div>
        )}

        {active ? (
          <>
            <div className="section-label">
              <span>{t.sectionHolding}</span>
              <span className="section-label__count">{snapshot.activeCount}</span>
            </div>
            <ul className="lease-list">
              {snapshot.tasks.map((lease) => (
                <LeaseRow
                  key={lease.id}
                  lease={lease}
                  lang={lang}
                  elapsed={elapsed}
                  onRelease={(id) => {
                    void release(id);
                  }}
                />
              ))}
              {snapshot.manual ? (
                <LeaseRow
                  lease={snapshot.manual}
                  lang={lang}
                  elapsed={elapsed}
                  onRelease={(id) => {
                    void release(id);
                  }}
                />
              ) : null}
            </ul>
          </>
        ) : status === "paused" && snapshot.lastRelease ? (
          <>
            <div className="section-label">
              <span>{t.sectionReleased}</span>
              <span className="section-label__count">
                {snapshot.lastRelease.tasks.length}
              </span>
            </div>
            <ul className="lease-list">
              {snapshot.lastRelease.tasks.map((lease) => (
                <LeaseRow
                  key={lease.id}
                  lease={lease}
                  lang={lang}
                  elapsed={elapsed}
                  released
                  reason={snapshot.lastRelease?.reason}
                />
              ))}
            </ul>
          </>
        ) : (
          <div className="empty">
            <div className="empty__flame" aria-hidden="true">
              <Flame />
            </div>
            <div className="empty__title">{t.emptyTitle}</div>
            <div className="empty__text">{t.emptyText}</div>
            <div className="empty__actions">
              <button
                className="btn btn--lg btn--primary"
                type="button"
                onClick={() => {
                  void lightLamp(false);
                }}
              >
                <Flame />
                {t.manualLamp}
              </button>
              <button
                className="btn btn--sm btn--secondary"
                type="button"
                onClick={() => {
                  void api.openOnboarding();
                }}
              >
                {t.guideLink}
              </button>
            </div>
          </div>
        )}

        {snapshot.sessions.length > 0 && (
          <>
            <div className="section-label">
              <span>{t.sectionSessions}</span>
              <span className="section-label__count">
                {snapshot.sessions.length}
              </span>
            </div>
            <ul className="session-list">
              {snapshot.sessions.map((session) => (
                <li className="session" key={session.id}>
                  <div className="session__main">
                    <div className="session__title">
                      {fill(t.sessionTitle, { name: session.clientName })}
                    </div>
                    <div className="session__sub">
                      {session.taskCount > 0
                        ? fill(t.sessionSubTasks, { count: session.taskCount })
                        : t.sessionSubIdle}
                    </div>
                  </div>
                  <span className="session__state">
                    <span className="dot" />
                    {t.sessionWaiting}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}

        {active && (
          <div className="power-note">
            {battery.charging ? <BatteryCharging /> : <Battery />}
            <span>{powerText}</span>
          </div>
        )}

        {snapshot.update && warning !== "updateAvailable" && (
          <button
            className="update-note"
            type="button"
            onClick={() => {
              void api.openSettings();
            }}
          >
            <Download />
            <span>{fill(t.updateTitle, { version: snapshot.update.version })}</span>
            <ArrowRight />
          </button>
        )}

        {error && <div className="inline-error">{error}</div>}
      </div>

      <footer className="popover__footer">
        <button
          className="btn btn--sm btn--danger"
          type="button"
          disabled={!active}
          onClick={() => {
            void api.openReleaseConfirm();
          }}
        >
          <Flame />
          {t.releaseAll}
        </button>
        <div className="footer__group">
          <button
            className="btn btn--sm btn--secondary"
            type="button"
            onClick={() => {
              void api.openSettings();
            }}
          >
            {t.settingsAction}
          </button>
          {snapshot.manual ? (
            <button
              className="btn btn--sm btn--primary"
              type="button"
              onClick={() => {
                void api.extinguishManualLamp();
              }}
            >
              {t.extinguish}
            </button>
          ) : null}
        </div>
      </footer>
    </section>
  );
}
