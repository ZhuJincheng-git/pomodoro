/**
 * Wire protocol between the plugin host (the React shell) and the sandboxed Web
 * Worker that executes a JavaScript plugin.
 *
 * Everything here is pure data and pure predicates: the generated worker
 * wrapper (`workerScript.ts`) and the host (`usePluginHost.ts`) are both built
 * from these constants, so the two sides cannot drift. The rules are:
 *
 * - the worker may only send `{type:'rpc'}` and `{type:'error'}` messages, and
 *   only the RPC methods listed in {@link WORKER_RPC_METHODS} are accepted by
 *   the host;
 * - the host only sends `{type:'event'}`, `{type:'settings'}` and
 *   `{type:'rpc-result'}` messages;
 * - the plugin id is bound by the host and is never taken from the worker.
 */
import type { PluginSettingValue } from '@/types/contract';

/** Channel name used by the worker for its one allowed inbound event family. */
export const PLUGIN_ORBIT_GLOBAL = 'orbit';

/**
 * RPC methods a plugin worker may call on the host. Anything else — including
 * a plugin posting `rpc` messages directly through `self.postMessage` — is
 * refused by the host with an error result.
 */
export const WORKER_RPC_METHODS = [
  'toast',
  'log',
  'storage.get',
  'storage.set',
  'storage.delete',
  'storage.list',
  'storage.clear',
  'celebration.show',
  'celebration.preview',
] as const;

export type WorkerRpcMethod = (typeof WORKER_RPC_METHODS)[number];

const RPC_METHOD_SET: ReadonlySet<string> = new Set(WORKER_RPC_METHODS);

/** Whether `value` names an RPC method the host is willing to serve. */
export function isWorkerRpcMethod(value: unknown): value is WorkerRpcMethod {
  return typeof value === 'string' && RPC_METHOD_SET.has(value);
}

/**
 * Defensive bounds. The worker wrapper truncates values before sending them;
 * the host enforces the same limits again because a hostile plugin can post
 * `rpc` messages directly instead of going through the `orbit` helper.
 */
export const WORKER_LIMITS = {
  /** Characters in a toast message. */
  toastMessage: 500,
  /** Characters in a data-URL toast thumbnail. */
  toastImage: 128 * 1024,
  /** Characters in a storage key (Rust enforces `[a-z0-9_.-]{1,64}`). */
  storageKey: 64,
  /** UTF-8 bytes in a JSON-encoded storage value (Rust caps values at 64 KiB). */
  storageValue: 64 * 1024,
  /** Arguments accepted by `orbit.log(...)`. */
  logArgs: 8,
  /** Characters per `orbit.log` argument. */
  logArg: 500,
  /** Characters in a celebration preset id. */
  celebrationPreset: 40,
  /** Characters in an error message reported by a worker. */
  errorMessage: 2000,
} as const;

/** `data:image/...` URL of bounded length, or `undefined` when not acceptable. */
export function sanitiseToastImage(value: unknown): string | undefined {
  if (typeof value !== 'string' || !value.startsWith('data:image/')) {
    return undefined;
  }
  return value.length <= WORKER_LIMITS.toastImage ? value : undefined;
}

/** Mirrors the Rust storage key contract: `[a-z0-9_.-]{1,64}`. */
const STORAGE_KEY_PATTERN = /^[a-z0-9_.-]{1,64}$/;

/** Storage keys stay a flat token (the worker may not address another plugin). */
export function isWorkerStorageKey(value: unknown): value is string {
  return typeof value === 'string' && STORAGE_KEY_PATTERN.test(value);
}

const utf8Encoder = new TextEncoder();

/** Storage values are JSON-encoded strings produced by the worker wrapper. */
export function isWorkerStorageValue(value: unknown): value is string {
  return (
    typeof value === 'string' && utf8Encoder.encode(value).length <= WORKER_LIMITS.storageValue
  );
}

/** Latest resolved settings snapshot pushed by the host. */
export type PluginSettingsSnapshot = Record<string, PluginSettingValue>;

/** Host → worker: a timer/app hook the plugin subscribed to. */
export interface WorkerEventMessage {
  type: 'event';
  event: string;
  /** JSON-encoded payload emitted by the Rust runtime. */
  payload: string;
}

/** Host → worker: the latest resolved plugin settings. */
export interface WorkerSettingsMessage {
  type: 'settings';
  value: PluginSettingsSnapshot;
}

/** Host → worker: response to a worker RPC call. */
export interface WorkerRpcResultMessage {
  type: 'rpc-result';
  id: number;
  ok: boolean;
  value?: unknown;
  error?: string;
}

export type HostToWorkerMessage =
  WorkerEventMessage | WorkerSettingsMessage | WorkerRpcResultMessage;

/** Worker → host: a call into the host bridge. */
export interface WorkerRpcMessage {
  type: 'rpc';
  id: number;
  method: string;
  params: Record<string, unknown>;
}

/** Worker → host: an uncaught plugin error (sync throw or unhandled rejection). */
export interface WorkerErrorMessage {
  type: 'error';
  message: string;
}

export type WorkerToHostMessage = WorkerRpcMessage | WorkerErrorMessage;
