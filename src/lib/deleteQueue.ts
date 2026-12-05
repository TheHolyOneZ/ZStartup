import { deleteEntry, type StartupEntry } from '@/lib/tauri';
import { useStartupStore } from '@/store/startupStore';
import { useUiStore } from '@/store/uiStore';

export const UNDO_MS = 5500;

const queued = new Map<string, { entry: StartupEntry; timer: ReturnType<typeof setTimeout> }>();
const running = new Set<string>();

export const isPendingDelete = (id: string) => queued.has(id) || running.has(id);

async function run(entry: StartupEntry) {
  queued.delete(entry.id);
  running.add(entry.id);
  try {
    await deleteEntry(entry);
  } catch (e) {
    useStartupStore.getState().restoreEntry(entry);
    useUiStore.getState().addToast({ type: 'error', message: String(e) });
  } finally {
    running.delete(entry.id);
  }
}

function undo(entry: StartupEntry) {
  const item = queued.get(entry.id);
  if (!item) return;
  clearTimeout(item.timer);
  queued.delete(entry.id);
  useStartupStore.getState().restoreEntry(entry);
}

export function scheduleDelete(entry: StartupEntry) {
  if (isPendingDelete(entry.id)) return;
  useStartupStore.getState().removeEntry(entry.id);
  queued.set(entry.id, { entry, timer: setTimeout(() => run(entry), UNDO_MS) });
  useUiStore.getState().addToast({
    type: 'info',
    message: `Deleted "${entry.name}"`,
    duration: UNDO_MS,
    action: { label: 'Undo', run: () => undo(entry) },
  });
}

export async function flushDeletes() {
  const items = [...queued.values()];
  items.forEach((item) => clearTimeout(item.timer));
  await Promise.all(items.map((item) => run(item.entry)));
}
