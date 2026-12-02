import clsx from "clsx";
import { type InputHTMLAttributes, useEffect, useRef } from "react";

interface CheckboxProps extends Omit<InputHTMLAttributes<HTMLInputElement>, "type"> {
  /** Shows a dash for "some but not all", which only script can set on a checkbox. */
  indeterminate?: boolean;
}

export function Checkbox({ indeterminate = false, className, ...props }: CheckboxProps) {
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (ref.current) {
      ref.current.indeterminate = indeterminate;
    }
  }, [indeterminate]);

  return (
    <input
      ref={ref}
      type="checkbox"
      className={clsx("size-3.5 align-middle accent-teal-600", className)}
      {...props}
    />
  );
}
