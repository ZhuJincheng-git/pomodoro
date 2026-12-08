import { useEffect, useState } from 'react';

import { chooseCsvPath, chooseDataDir } from '@/api/system';
import { GroupHeading, SettingsRow } from '@/components/ui/SettingsRow';
import { Modal } from '@/components/ui/Modal';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { ipc } from '@/api/ipc';
import { exportSessionsCsv, historyStore } from '@/store/history';
import { pushToast } from '@/store/ui';
import type { StorageInfo } from '@/types/contract';

/** A data-folder change waiting for the user's confirmation. */
interface PendingStorageChange {
  kind: 'move' | 'reset';
  target: string;
}

export function DataGroup(): React.JSX.Element {
  const { t } = useI18n();
  const sessions = useStore(historyStore, (state) => state.sessions);
  const [storage, setStorage] = useState<StorageInfo | null>(null);
  const [pending, setPending] = useState<PendingStorageChange | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void ipc
      .storageInfo()
      .then((info) => {
        if (!cancelled) {
          setStorage(info);
        }
      })
      .catch((error: unknown) => {
        console.warn('[settings] could not read the data folder', error);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleExport = (): void => {
    if (sessions.length === 0) {
      pushToast(t('data.exportEmpty'));
      return;
    }
    void (async () => {
      try {
        const path = await chooseCsvPath(t('data.exportTitle'));
        if (!path) {
          return;
        }
        const count = await exportSessionsCsv(path);
        pushToast(t('data.exportSuccess', { count }), 'success');
      } catch (error) {
        console.error('[history] export failed', error);
        pushToast(t('data.exportFailed'), 'error');
      }
    })();
  };

  const chooseFolder = (): void => {
    void (async () => {
      try {
        const target = await chooseDataDir(t('data.dirMoveTitle'), storage?.dataDir);
        if (!target) {
          return;
        }
        setPending({ kind: 'move', target });
      } catch (error) {
        console.error('[settings] could not choose the data folder', error);
        pushToast(t('data.dirFailed'), 'error');
      }
    })();
  };

  const openFolder = (): void => {
    void ipc.openDataDir().catch((error: unknown) => {
      console.error('[settings] could not open the data folder', error);
      pushToast(t('data.dirFailed'), 'error');
    });
  };

  const confirmChange = (): void => {
    if (!pending || busy) {
      return;
    }
    setBusy(true);
    void (async () => {
      try {
        if (pending.kind === 'reset') {
          await ipc.resetDataDir();
        } else {
          await ipc.setDataDir(pending.target);
        }
        // The app relaunches immediately; nothing after this point runs.
        await ipc.restartApp();
      } catch (error) {
        console.error('[settings] could not change the data folder', error);
        setBusy(false);
        setPending(null);
        pushToast(t('data.dirFailed'), 'error');
      }
    })();
  };

  const portable = storage?.mode === 'portable';
  const canReset = storage?.mode === 'custom' || portable;

  return (
    <div className="grp">
      <GroupHeading>{t('settings.data')}</GroupHeading>
      <SettingsRow
        icon="folder"
        label={portable ? t('settings.dataDirPortable') : t('settings.dataDir')}
        value={
          <span className="storage-path" title={storage?.dataDir ?? ''}>
            {storage?.dataDir ?? '…'}
          </span>
        }
        onClick={chooseFolder}
        title={portable ? t('data.dirPortableHint') : t('data.dirChangeHint')}
      />
      <SettingsRow
        icon="folder"
        label={t('settings.openDataDir')}
        onClick={openFolder}
        title={t('settings.openDataDir')}
      />
      {canReset ? (
        <SettingsRow
          icon="reset"
          label={portable ? t('settings.dataDirResetPortable') : t('settings.dataDirReset')}
          onClick={() => {
            if (!storage) {
              return;
            }
            setPending({ kind: 'reset', target: storage.defaultDir });
          }}
          title={t('data.dirResetHint')}
        />
      ) : null}
      <SettingsRow
        icon="download"
        label={t('settings.export')}
        value="CSV"
        onClick={handleExport}
        title={t('data.export')}
      />

      {pending ? (
        <Modal
          title={pending.kind === 'reset' ? t('data.dirResetTitle') : t('data.dirMoveTitle')}
          onClose={() => {
            if (!busy) {
              setPending(null);
            }
          }}
          className="storage-modal"
        >
          <div className="storage-body">
            <p className="storage-text">
              {pending.kind === 'reset' ? t('data.dirResetBody') : t('data.dirMoveBody')}
            </p>
            <div className="storage-paths">
              <div className="storage-path-row">
                <span>{t('data.dirCurrent')}</span>
                <code title={storage?.dataDir}>{storage?.dataDir ?? '…'}</code>
              </div>
              <div className="storage-path-row">
                <span>{pending.kind === 'reset' ? t('data.dirDefault') : t('data.dirTarget')}</span>
                <code title={pending.target}>{pending.target}</code>
              </div>
            </div>
            <div className="storage-actions">
              <button
                type="button"
                className="storage-btn"
                disabled={busy}
                onClick={() => {
                  setPending(null);
                }}
              >
                {t('common.cancel')}
              </button>
              <button
                type="button"
                className="storage-btn is-primary"
                disabled={busy}
                onClick={confirmChange}
              >
                {busy
                  ? t('data.dirWorking')
                  : pending.kind === 'reset'
                    ? t('data.dirReset')
                    : t('data.dirMove')}
              </button>
            </div>
          </div>
        </Modal>
      ) : null}
    </div>
  );
}
