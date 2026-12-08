import { describe, expect, it } from 'vitest';

import { isExecutable, needsTrust } from '@/plugins/trust';
import type { AppSettings, PluginCode } from '@/types/contract';

const javascriptCode: PluginCode = {
  runtime: 'javascript',
  entry: 'main.js',
  interpreter: null,
  args: [],
  hooks: ['heartbeat'],
  heartbeat: null,
};

function makeTrust(
  trustedPlugins: Record<string, boolean> = {},
): Pick<AppSettings, 'trustedPlugins'> {
  return { trustedPlugins };
}

describe('needsTrust', () => {
  it('requires trust for third-party plugins that ship code', () => {
    expect(
      needsTrust({ id: 'com.example.code', builtin: false, code: javascriptCode }, makeTrust()),
    ).toBe(true);
  });

  it('does not require trust for declarative-only plugins', () => {
    expect(needsTrust({ id: 'com.example.plain', builtin: false, code: null }, makeTrust())).toBe(
      false,
    );
  });

  it('does not require trust for built-in plugins', () => {
    expect(
      needsTrust({ id: 'orbit.white-noise', builtin: true, code: javascriptCode }, makeTrust()),
    ).toBe(false);
  });

  it('does not ask again once the user trusted the plugin', () => {
    expect(
      needsTrust(
        { id: 'com.example.code', builtin: false, code: javascriptCode },
        makeTrust({ 'com.example.code': true }),
      ),
    ).toBe(false);
  });

  it('still requires trust for an explicitly untrusted plugin', () => {
    expect(
      needsTrust(
        { id: 'com.example.code', builtin: false, code: javascriptCode },
        makeTrust({ 'com.example.code': false }),
      ),
    ).toBe(true);
  });
});

describe('isExecutable', () => {
  it('marks third-party plugins with code', () => {
    expect(isExecutable({ id: 'a', builtin: false, code: javascriptCode })).toBe(true);
  });

  it('ignores declarative and built-in plugins', () => {
    expect(isExecutable({ id: 'a', builtin: false, code: null })).toBe(false);
    expect(isExecutable({ id: 'b', builtin: true, code: javascriptCode })).toBe(false);
  });
});
