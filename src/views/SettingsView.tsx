/** Settings view: two quiet columns of grouped rows, like the reference design. */
import '@/styles/settings.css';

import { AppearanceGroup } from '@/components/settings/AppearanceGroup';
import { BehaviorGroup } from '@/components/settings/BehaviorGroup';
import { DataGroup } from '@/components/settings/DataGroup';
import { DurationGroup } from '@/components/settings/DurationGroup';
import { StatsGroup } from '@/components/settings/StatsGroup';
import { useStore } from '@/hooks/useStore';
import { settingsStore } from '@/store/settings';

export function SettingsView(): React.JSX.Element | null {
  const settings = useStore(settingsStore, (state) => state.settings);

  // The shell gates every view on bootstrap, but stay defensive: the store is
  // empty until the Rust `bootstrap` command resolves.
  if (!settings) {
    return null;
  }

  return (
    <div className="sheet">
      <div className="list">
        <div className="scol">
          <DurationGroup settings={settings} />
          <StatsGroup settings={settings} />
          <DataGroup />
        </div>
        <div className="scol">
          <BehaviorGroup settings={settings} />
          <AppearanceGroup settings={settings} />
        </div>
      </div>
    </div>
  );
}
