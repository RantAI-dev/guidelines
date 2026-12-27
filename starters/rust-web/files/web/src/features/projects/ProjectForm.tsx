import { Button, FormActions, FormError, TextField } from "../../ui";
import { type Project, useSaveProject } from "./queries";

type Props = { project?: Project; onDone: () => void };

/** Creates a project, or changes `project`. */
export function ProjectForm({ project, onDone }: Props) {
  const save = useSaveProject(project?.id);

  function submit(form: FormData) {
    save.mutate({ name: String(form.get("name")) }, { onSuccess: onDone });
  }

  return (
    <form
      className="grid gap-4 py-4"
      onSubmit={(event) => {
        event.preventDefault();
        submit(new FormData(event.currentTarget));
      }}
    >
      <FormError error={save.error} />
      <TextField
        label="Name"
        name="name"
        defaultValue={project?.name}
        error={save.error?.fields.name}
      />
      <FormActions>
        <Button type="submit" look="primary" isBusy={save.isPending}>
          {project === undefined ? "Create project" : "Save name"}
        </Button>
        <Button onClick={onDone}>Cancel</Button>
      </FormActions>
    </form>
  );
}
