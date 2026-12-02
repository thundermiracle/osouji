import clsx from "clsx";
import { ArrowDown, ArrowUp, FolderOpen } from "lucide-react";
import { useId, useMemo, useState } from "react";
import type { CleanupItem } from "../backend/contracts";
import { HINT_INFO, itemTitle } from "../features/categories";
import { formatAge, formatBytes, formatCount, shortenHome } from "../features/format";
import { removableItems, type SortKey, type SortOrder, sortItems } from "../features/selection";
import { Checkbox } from "./ui/Checkbox";

interface ItemTableProps {
  items: readonly CleanupItem[];
  selected: ReadonlySet<string>;
  home: string;
  now: number;
  /** What the date column shows, and its heading. */
  dateLabel: string;
  dateOf: (item: CleanupItem) => number | null;
  /** How the list is sorted until a column heading is clicked. */
  initialSort: SortOrder;
  busy: boolean;
  onToggle: (id: string) => void;
  onSelect: (ids: Iterable<string>) => void;
  onReveal: (id: string) => void;
}

export function ItemTable({
  items,
  selected,
  home,
  now,
  dateLabel,
  dateOf,
  initialSort,
  busy,
  onToggle,
  onSelect,
  onReveal,
}: ItemTableProps) {
  const [order, setOrder] = useState<SortOrder>(initialSort);
  const sorted = useMemo(() => sortItems(items, order, itemTitle, dateOf), [items, order, dateOf]);
  const checkable = removableItems(items);
  const checkedCount = checkable.filter((item) => selected.has(item.id)).length;
  const allChecked = checkable.length > 0 && checkedCount === checkable.length;

  const sortBy = (key: SortKey) =>
    setOrder((previous) =>
      previous.key === key
        ? { key, descending: !previous.descending }
        : { key, descending: key !== "name" },
    );

  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <table className="w-full table-fixed border-collapse text-[13px]">
        <colgroup>
          <col className="w-14" />
          <col />
          <col className="w-28" />
          <col className="w-32" />
        </colgroup>
        <thead className="sticky top-0 z-10 bg-white/90 backdrop-blur dark:bg-zinc-900/90">
          <tr className="border-b border-zinc-200 text-[11px] text-zinc-500 dark:border-zinc-800">
            <th className="py-2 pl-8 text-left font-normal">
              <Checkbox
                checked={allChecked}
                indeterminate={checkedCount > 0 && !allChecked}
                disabled={busy || checkable.length === 0}
                onChange={() => onSelect(allChecked ? [] : checkable.map((item) => item.id))}
                aria-label="すべて選択"
              />
            </th>
            <th className="text-left font-normal">
              <SortHeader label="名前" sortKey="name" order={order} onSort={sortBy} />
            </th>
            <th className="text-left font-normal">
              <SortHeader label={dateLabel} sortKey="date" order={order} onSort={sortBy} />
            </th>
            <th className="pr-8 text-right font-normal">
              <SortHeader label="サイズ" sortKey="size" order={order} onSort={sortBy} />
            </th>
          </tr>
        </thead>
        <tbody>
          {sorted.map((item) => (
            <ItemRow
              key={item.id}
              item={item}
              checked={selected.has(item.id)}
              home={home}
              date={formatAge(dateOf(item), now)}
              busy={busy}
              onToggle={onToggle}
              onReveal={onReveal}
            />
          ))}
        </tbody>
      </table>
    </div>
  );
}

function SortHeader({
  label,
  sortKey,
  order,
  onSort,
}: {
  label: string;
  sortKey: SortKey;
  order: SortOrder;
  onSort: (key: SortKey) => void;
}) {
  const active = order.key === sortKey;
  const Arrow = order.descending ? ArrowDown : ArrowUp;
  return (
    <button
      type="button"
      onClick={() => onSort(sortKey)}
      className={clsx(
        "inline-flex items-center gap-1 rounded px-1 py-0.5 hover:bg-zinc-100 dark:hover:bg-zinc-800",
        active && "font-medium text-zinc-800 dark:text-zinc-200",
      )}
    >
      {label}
      {active && <Arrow className="size-3" aria-hidden />}
    </button>
  );
}

function ItemRow({
  item,
  checked,
  home,
  date,
  busy,
  onToggle,
  onReveal,
}: {
  item: CleanupItem;
  checked: boolean;
  home: string;
  date: string;
  busy: boolean;
  onToggle: (id: string) => void;
  onReveal: (id: string) => void;
}) {
  const checkboxId = useId();
  const hint = item.hint ? HINT_INFO[item.hint] : null;

  return (
    <tr
      className={clsx(
        "group border-b border-zinc-100 dark:border-zinc-800/70",
        checked
          ? "bg-teal-50/70 dark:bg-teal-950/25"
          : "hover:bg-zinc-50 dark:hover:bg-zinc-800/40",
      )}
    >
      <td className="py-2 pl-8 align-middle">
        <Checkbox
          id={checkboxId}
          checked={checked}
          disabled={busy || !item.removable}
          onChange={() => onToggle(item.id)}
        />
      </td>
      <td className="py-2 pr-4">
        <div className="flex min-w-0 items-center gap-2">
          <label
            htmlFor={checkboxId}
            className={clsx("min-w-0 flex-1", !item.removable && "opacity-60")}
          >
            <span className="flex min-w-0 items-center gap-1.5">
              <span className="truncate font-medium">{itemTitle(item)}</span>
              {item.category === "projectArtifacts" && (
                <span className="shrink-0 rounded bg-zinc-100 px-1.5 py-px font-mono text-[11px] text-zinc-600 dark:bg-zinc-800 dark:text-zinc-300">
                  {item.name}
                </span>
              )}
              {item.version && (
                <span className="shrink-0 text-[11px] text-zinc-400 tabular-nums">
                  {item.version}
                </span>
              )}
              {hint && (
                <span
                  title={hint.explanation}
                  className={clsx(
                    "shrink-0 rounded-full border px-1.5 text-[10px] leading-4",
                    hint.tone === "caution"
                      ? "border-amber-300 text-amber-700 dark:border-amber-700 dark:text-amber-300"
                      : "border-sky-300 text-sky-700 dark:border-sky-700 dark:text-sky-300",
                  )}
                >
                  {hint.label}
                </span>
              )}
            </span>
            {/* What a tool removes has no file: the command that removes it stands in. */}
            {item.command ? (
              <span
                className="block truncate font-mono text-[11px] text-zinc-500"
                title={item.command}
              >
                {item.command}
              </span>
            ) : (
              <span className="block truncate text-[11px] text-zinc-500" title={item.path}>
                {shortenHome(item.path, home)} ·{" "}
                {item.related.length > 0
                  ? `関連ファイル ${formatCount(item.related.length)} か所（${formatBytes(item.relatedBytes)}）`
                  : `${formatCount(item.fileCount)} ファイル`}
              </span>
            )}
          </label>
          {!item.command && (
            <button
              type="button"
              title="Finder で表示"
              aria-label={`${itemTitle(item)} を Finder で表示`}
              onClick={() => onReveal(item.id)}
              className="shrink-0 rounded p-1 text-zinc-400 opacity-0 group-hover:opacity-100 hover:bg-zinc-200/70 hover:text-zinc-700 focus-visible:opacity-100 dark:hover:bg-zinc-700 dark:hover:text-zinc-200"
            >
              <FolderOpen className="size-3.5" aria-hidden />
            </button>
          )}
        </div>
      </td>
      <td className="text-[12px] text-zinc-500">{date}</td>
      <td className="pr-8 text-right tabular-nums">{formatBytes(item.sizeBytes)}</td>
    </tr>
  );
}
