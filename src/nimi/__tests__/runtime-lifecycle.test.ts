import { afterEach, describe, expect, it, vi } from 'vitest';
import type { NimiAppSessionSnapshot, NimiShellElement } from '@nimiplatform/app-shell';
import {
  applySessionSnapshotTransition,
  getAccountEpoch,
  getActiveNimiOperationCount,
  getActiveViewKey,
  registerActiveNimiOperation,
  resetLifecycleStateForTests,
  startPassiveNimiLifecycleObserver,
} from '../runtime';

function makeSnapshot(
  overrides: Partial<Pick<NimiAppSessionSnapshot, 'revoked' | 'view' | 'identity'>> = {},
): Pick<NimiAppSessionSnapshot, 'revoked' | 'view' | 'identity'> {
  return {
    revoked: false,
    view: null,
    identity: { status: 'checking' },
    ...overrides,
  };
}

describe('App Shell 0.28.0 lifecycle hard-cut', () => {
  afterEach(() => {
    resetLifecycleStateForTests();
  });

  it('never treats snapshot.view === null as revocation', () => {
    const onSessionReset = vi.fn();
    const res = applySessionSnapshotTransition(
      makeSnapshot({ revoked: false, view: null, identity: { status: 'checking' } }),
      { onSessionReset },
    );

    expect(res).toBeNull();
    expect(getAccountEpoch()).toBe(0);
    expect(onSessionReset).not.toHaveBeenCalled();
  });

  it('preserves accountEpoch across same-view transient disconnect and reconnect', () => {
    const shell = document.createElement('div') as unknown as NimiShellElement;
    const onTransient = vi.fn();
    const onReset = vi.fn();
    const abortFn = vi.fn();

    const stop = startPassiveNimiLifecycleObserver({
      onTransientDisconnect: onTransient,
      onSessionReset: onReset,
      resolveShell: async () => shell,
    });

    return Promise.resolve().then(() => {
      shell.dispatchEvent(
        new CustomEvent('nimi:scope-change', {
          detail: { scope: { viewKey: 'view-alpha' }, viewKey: 'view-alpha', retained: false, reason: 'connected' },
        }),
      );
      expect(getActiveViewKey()).toBe('view-alpha');
      expect(getAccountEpoch()).toBe(0);

      registerActiveNimiOperation(abortFn);
      expect(getActiveNimiOperationCount()).toBe(1);

      shell.dispatchEvent(
        new CustomEvent('nimi:scope-change', {
          detail: { scope: null, viewKey: 'view-alpha', retained: true, reason: 'transient-disconnect' },
        }),
      );
      expect(abortFn).toHaveBeenCalledTimes(1);
      expect(onTransient).toHaveBeenCalledTimes(1);
      expect(onReset).not.toHaveBeenCalled();
      expect(getAccountEpoch()).toBe(0);

      // Reconnect with same persistent viewKey keeps epoch intact.
      shell.dispatchEvent(
        new CustomEvent('nimi:scope-change', {
          detail: { scope: { viewKey: 'view-alpha' }, viewKey: 'view-alpha', retained: false, reason: 'connected' },
        }),
      );
      expect(getAccountEpoch()).toBe(0);
      expect(onReset).not.toHaveBeenCalled();
      stop();
    });
  });

  it('increments accountEpoch and aborts active requests on snapshot.revoked === true', () => {
    const onSessionReset = vi.fn();
    const cancel = vi.fn();

    applySessionSnapshotTransition(
      makeSnapshot({
        revoked: false,
        view: { viewKey: 'view-alpha', scope: null },
        identity: {
          status: 'signed-in',
          user: { displayName: 'Alice' },
          viewKey: 'view-alpha',
          signal: new AbortController().signal,
        },
      }),
      { onSessionReset },
    );

    registerActiveNimiOperation(cancel);
    const reason = applySessionSnapshotTransition(
      makeSnapshot({ revoked: true, view: null, identity: { status: 'signed-out' } }),
      { onSessionReset },
    );

    expect(reason).toBe('revoked');
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(getAccountEpoch()).toBe(1);
    expect(getActiveViewKey()).toBeNull();
    expect(onSessionReset).toHaveBeenCalledWith('revoked', 1);
  });

  it('increments accountEpoch on cross-account view switch and true sign-out', () => {
    const onSessionReset = vi.fn();
    const cancel = vi.fn();

    applySessionSnapshotTransition(
      makeSnapshot({
        revoked: false,
        view: { viewKey: 'view-user-a', scope: null },
        identity: {
          status: 'signed-in',
          user: { displayName: 'User A' },
          viewKey: 'view-user-a',
          signal: new AbortController().signal,
        },
      }),
      { onSessionReset },
    );
    expect(getAccountEpoch()).toBe(0);

    registerActiveNimiOperation(cancel);
    const switched = applySessionSnapshotTransition(
      makeSnapshot({
        revoked: false,
        view: { viewKey: 'view-user-b', scope: null },
        identity: {
          status: 'signed-in',
          user: { displayName: 'User B' },
          viewKey: 'view-user-b',
          signal: new AbortController().signal,
        },
      }),
      { onSessionReset },
    );

    expect(switched).toBe('account-switched');
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(getAccountEpoch()).toBe(1);
    expect(getActiveViewKey()).toBe('view-user-b');

    const signedOut = applySessionSnapshotTransition(
      makeSnapshot({ revoked: false, view: null, identity: { status: 'signed-out' } }),
      { onSessionReset },
    );
    expect(signedOut).toBe('signed-out');
    expect(getAccountEpoch()).toBe(2);
    expect(getActiveViewKey()).toBeNull();
  });
});
