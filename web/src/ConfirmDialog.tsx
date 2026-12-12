type Props = {
  title: string;
  message: string;
  details?: string;
  confirmLabel: string;
  destructive?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
};

export default function ConfirmDialog({
  title,
  message,
  details,
  confirmLabel,
  destructive = false,
  onConfirm,
  onCancel,
}: Props) {
  return (
    <div className="confirm-scrim" role="presentation">
      <section
        className="confirm-dialog"
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
        aria-describedby="confirm-message"
      >
        <div className="confirm-dialog-heading">
          <div className={`confirm-icon ${destructive ? "destructive" : ""}`}>
            <span className="material-symbols-rounded" aria-hidden="true">
              {destructive ? "warning" : "info"}
            </span>
          </div>
          <div>
            <h2 id="confirm-title">{title}</h2>
            <p id="confirm-message">{message}</p>
          </div>
        </div>
        {details && <div className="confirm-details">{details}</div>}
        <div className="confirm-actions">
          <button className="secondary-button" onClick={onCancel}>Cancel</button>
          <button
            className={destructive ? "danger-button" : "primary-button"}
            onClick={onConfirm}
            autoFocus
          >
            {confirmLabel}
          </button>
        </div>
      </section>
    </div>
  );
}
