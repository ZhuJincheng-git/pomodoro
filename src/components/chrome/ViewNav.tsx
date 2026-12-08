import { Icon, type IconName } from '@/components/ui/Icon';
import { useStore } from '@/hooks/useStore';
import { useI18n } from '@/i18n';
import { cn } from '@/lib/cn';
import { timerStore } from '@/store/timer';
import { setView, uiStore } from '@/store/ui';
import type { ViewId } from '@/types/contract';

interface NavItem {
  view: ViewId;
  icon: IconName;
  labelKey: 'nav.timer' | 'nav.plugins' | 'nav.history' | 'nav.settings';
  className?: string;
}

const LEFT_ITEMS: NavItem[] = [
  { view: 'settings', icon: 'settings', labelKey: 'nav.settings' },
  { view: 'plugins', icon: 'grid', labelKey: 'nav.plugins' },
];

const TIMER_ITEM: NavItem = {
  view: 'timer',
  icon: 'timer',
  labelKey: 'nav.timer',
  className: 'nav-center',
};

const RIGHT_ITEMS: NavItem[] = [{ view: 'history', icon: 'history', labelKey: 'nav.history' }];

/** Navigation: settings / plugins / timer / history. */
export function ViewNav(): React.JSX.Element {
  const { t } = useI18n();
  const view = useStore(uiStore, (state) => state.view);
  const running = useStore(timerStore, (state) => state.snapshot?.status === 'running');
  // A running timer blinks on the dial icon while another view is open.
  const timerLive = running && view !== 'timer';

  const renderItem = (item: NavItem, live = false): React.JSX.Element => (
    <button
      key={item.view}
      type="button"
      className={cn('nav-btn', view === item.view && 'on', live && 'live', item.className)}
      aria-label={t(item.labelKey)}
      aria-current={view === item.view ? 'page' : undefined}
      title={t(item.labelKey)}
      onClick={() => {
        setView(item.view);
      }}
    >
      <span className="icon">
        <Icon name={item.icon} />
      </span>
    </button>
  );

  return (
    <nav className="vnav">
      <div className="nav-group">{LEFT_ITEMS.map((item) => renderItem(item))}</div>
      {renderItem(TIMER_ITEM, timerLive)}
      {RIGHT_ITEMS.map((item) => renderItem(item))}
    </nav>
  );
}
