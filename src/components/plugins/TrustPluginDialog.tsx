/**
 * Security warning shown before a third-party executable plugin is enabled.
 *
 * Rendered as a small modal: warning icon, a one-sentence risk statement, the
 * plugin identity and a cancel / destructive-confirm pair. The caller owns the
 * state and performs the trust + enable write only when the user confirms.
 */
import { Modal } from '@/components/ui/Modal';
import { useI18n } from '@/i18n';

export interface TrustPluginDialogProps {
  pluginName: string;
  author: string | null;
  onCancel: () => void;
  onConfirm: () => void;
}

export function TrustPluginDialog({
  pluginName,
  author,
  onCancel,
  onConfirm,
}: TrustPluginDialogProps): React.JSX.Element {
  const { t } = useI18n();

  return (
    <Modal title={t('plugins.trustTitle')} onClose={onCancel} className="trust-modal">
      <div className="trust-body">
        <div className="trust-head">
          <svg
            className="trust-icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.75"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M12 4.2 21 20H3z" />
            <path d="M12 10v4.4" />
            <path d="M12 17.6h.01" />
          </svg>
          <p className="trust-text">{t('plugins.trustBody')}</p>
        </div>

        <div className="trust-target">
          <span className="trust-name">{pluginName}</span>
          {author ? (
            <span className="trust-author">{t('plugins.trustAuthor', { author })}</span>
          ) : null}
        </div>

        <div className="trust-actions">
          <button type="button" className="trust-btn" onClick={onCancel}>
            {t('plugins.trustCancel')}
          </button>
          <button type="button" className="trust-btn is-danger" onClick={onConfirm}>
            {t('plugins.trustConfirm')}
          </button>
        </div>
      </div>
    </Modal>
  );
}
