import clsx from "clsx";
import type { LucideIcon } from "lucide-react";

const BOXES = {
  sm: "size-5 rounded-[5px]",
  md: "size-8 rounded-lg",
  lg: "size-10 rounded-[10px]",
};

const GLYPHS = {
  sm: "size-3",
  md: "size-[18px]",
  lg: "size-[22px]",
};

/** A white glyph on a colored rounded square, like the icons in System Settings. */
export function IconTile({
  icon: Icon,
  tint,
  size = "md",
}: {
  icon: LucideIcon;
  tint: string;
  size?: keyof typeof BOXES;
}) {
  return (
    <span
      className={clsx(
        "inline-flex shrink-0 items-center justify-center text-white shadow-xs",
        tint,
        BOXES[size],
      )}
    >
      <Icon className={GLYPHS[size]} strokeWidth={2.2} aria-hidden />
    </span>
  );
}
