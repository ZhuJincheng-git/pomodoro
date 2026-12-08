import { OrbitMark } from '@/components/ui/Icon';
import { useI18n } from '@/i18n';
import { cn } from '@/lib/cn';

export interface BootScreenProps {
  ready: boolean;
  error: string | null;
}

/** Covers the transparent window until the first state arrives. */
export function BootScreen({ ready, error }: BootScreenProps): React.JSX.Element {
  const { t } = useI18n();
  const hidden = ready && !error;

  return (
    <div className={cn('boot', hidden && 'is-hidden')} aria-hidden={hidden}>
      <OrbitMark className="boot-mark" />
      {error ? (
        <div className="boot-error">
          <p>{error}</p>
          <button
            type="button"
            className="boot-retry"
            onClick={() => {
              window.location.reload();
            }}
          >
            {t('error.retry')}
          </button>
        </div>
      ) : (
        <div className="boot-title">{t('app.name')}</div>
      )}
    </div>
  );
}
