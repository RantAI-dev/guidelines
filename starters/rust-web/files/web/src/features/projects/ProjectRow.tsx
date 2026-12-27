import { useState } from "react";
import { formatDay } from "../../lib/format";
import { Badge, Button, FormError, ListRow } from "../../ui";
import { ProjectForm } from "./ProjectForm";
import { type Project, useArchiveProject } from "./queries";

export function ProjectRow({ project }: { project: Project }) {
  const [isEditing, setIsEditing] = useState(false);
  const archive = useArchiveProject(project.id);

  if (isEditing) return <ProjectForm project={project} onDone={() => setIsEditing(false)} />;
  return (
    <>
      <ListRow
        title={project.name}
        note={`Created ${formatDay(project.createdAt)}`}
        badge={project.isArchived && <Badge>Archived</Badge>}
        actions={
          !project.isArchived && (
            <>
              <Button onClick={() => setIsEditing(true)}>Rename</Button>
              <Button look="danger" onClick={() => archive.mutate()} isBusy={archive.isPending}>
                Archive
              </Button>
            </>
          )
        }
      />
      <FormError error={archive.error} />
    </>
  );
}
