import { useState } from "react";
import { Icon } from "./Icon";
import type { AppConfig } from "../types";

export function Onboarding({
  config,
  onSave,
}: {
  config: AppConfig;
  onSave: (config: AppConfig) => void;
}) {
  const [step, setStep] = useState<"system" | "name">(
    config.windowsVersion ? "name" : "system",
  );
  const [version, setVersion] = useState<"10" | "11">(
    config.windowsVersion === "10" ? "10" : "11",
  );
  const [nickname, setNickname] = useState(config.nickname);

  const finish = () => {
    const name = nickname.trim();
    if (!name) return;
    onSave({ onboarded: true, windowsVersion: version, nickname: name });
  };

  return (
    <div className="onboarding" role="dialog" aria-modal="true" aria-label="Первый запуск">
      <div className="onboarding-card">
        <div className="onboarding-brand">
          <span className="brand-mark">V</span>
          <span>VoidTweaker</span>
        </div>

        <div className="onboarding-progress" aria-hidden="true">
          <span className={step === "system" ? "step-active" : ""} />
          <span className={step === "name" ? "step-active" : ""} />
        </div>

        {step === "system" ? (
          <>
            <div className="eyebrow">Шаг 1 из 2</div>
            <h2 className="onboarding-title">Версия Windows</h2>
            <p className="onboarding-text">
              Влияет на набор служб и политик. Значение хранится в config.json.
            </p>
            <div className="choice-grid">
              {(["10", "11"] as const).map((value) => (
                <button
                  key={value}
                  type="button"
                  className={`choice ${version === value ? "choice-active" : ""}`}
                  aria-pressed={version === value}
                  onClick={() => setVersion(value)}
                >
                  <span className="choice-label">Windows {value}</span>
                  <span className="choice-hint">
                    {value === "10" ? "Классическая панель задач" : "Панель и планировщик Windows 11"}
                  </span>
                  {version === value && <Icon name="check" />}
                </button>
              ))}
            </div>
            <div className="onboarding-actions">
              <button type="button" className="primary-button" onClick={() => setStep("name")}>
                Продолжить
              </button>
            </div>
          </>
        ) : (
          <>
            <div className="eyebrow">Шаг 2 из 2</div>
            <h2 className="onboarding-title">Имя</h2>
            <p className="onboarding-text">
              Имя хранится в config.json. Появляется в приветствии при каждом запуске.
            </p>
            <label className="onboarding-field">
              <span>Имя</span>
              <input
                autoFocus
                value={nickname}
                maxLength={32}
                placeholder="Alex"
                onChange={(event) => setNickname(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") finish();
                }}
              />
            </label>
            <div className="onboarding-actions">
              <button type="button" className="ghost-button" onClick={() => setStep("system")}>
                Назад
              </button>
              <button
                type="button"
                className="primary-button"
                disabled={!nickname.trim()}
                onClick={finish}
              >
                Сохранить
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
