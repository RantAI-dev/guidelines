import { type ReactNode, useId } from "react";

type FieldProps = {
  label: string;
  name: string;
  defaultValue?: string | undefined;
  /** What is wrong with it: `save.error?.fields.name`. */
  error?: string | undefined;
};

const box =
  "h-9 w-full rounded-md border border-line bg-surface px-3 text-ink aria-invalid:border-danger";

function Field({ label, id, error, children }: FieldProps & { id: string; children: ReactNode }) {
  return (
    <div className="grid min-w-0 flex-1 gap-1.5">
      <label htmlFor={id} className="font-medium text-sm">
        {label}
      </label>
      {children}
      {error !== undefined && (
        <p id={`${id}-error`} className="text-danger text-sm">
          {error}
        </p>
      )}
    </div>
  );
}

function describe(id: string, error: string | undefined) {
  return error === undefined
    ? { id }
    : { id, "aria-invalid": true, "aria-describedby": `${id}-error` };
}

export function TextField(
  props: FieldProps & { type?: "text" | "number" | "date" | "password"; placeholder?: string },
) {
  const id = useId();
  const { name, defaultValue, type = "text", placeholder } = props;
  return (
    <Field {...props} id={id}>
      <input
        {...describe(id, props.error)}
        {...{ name, type, defaultValue, placeholder }}
        autoComplete="off"
        className={box}
      />
    </Field>
  );
}

export function SelectField(props: FieldProps & { options: { value: string; label: string }[] }) {
  const id = useId();
  return (
    <Field {...props} id={id}>
      <select
        {...describe(id, props.error)}
        name={props.name}
        defaultValue={props.defaultValue}
        className={box}
      >
        {props.options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </Field>
  );
}
