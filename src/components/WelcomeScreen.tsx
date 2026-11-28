import { useEffect } from "react";

export function WelcomeScreen({
  greeting,
  nickname,
  details,
  onDone,
}: {
  greeting: string;
  nickname: string;
  details: string;
  onDone: () => void;
}) {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" || event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        onDone();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onDone]);

  return (
    <div
      className="welcome"
      role="dialog"
      aria-modal="true"
      aria-label="Приветствие"
      onClick={onDone}
    >
      <div className="welcome-inner">
        <div className="welcome-mark">V</div>
        <p className="welcome-line">
          {greeting}, <strong>{nickname}</strong>
        </p>
        <p className="welcome-sub">{details}</p>
      </div>
      <div className="welcome-footer">
        <div className="welcome-rule">
          <span />
        </div>
        <div className="welcome-hint">Нажмите, чтобы продолжить</div>
      </div>
    </div>
  );
}
