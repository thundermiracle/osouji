import { useCallback, useEffect, useState } from "react";
import { readFlag, writeFlag } from "./storedFlag";

const KEY = "osouji.sidebarCollapsed";

/** Whether the sidebar shows only icons, remembered across launches. */
export function useSidebarCollapsed(): [boolean, () => void] {
  const [collapsed, setCollapsed] = useState(() => readFlag(KEY));

  useEffect(() => {
    writeFlag(KEY, collapsed);
  }, [collapsed]);

  const toggle = useCallback(() => setCollapsed((previous) => !previous), []);

  return [collapsed, toggle];
}
