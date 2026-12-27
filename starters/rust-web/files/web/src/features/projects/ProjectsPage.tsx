import { useState } from "react";
import { Button, PagedList, Screen } from "../../ui";
import { ProjectForm } from "./ProjectForm";
import { ProjectRow } from "./ProjectRow";
import { useProjects } from "./queries";

export function ProjectsPage() {
  const projects = useProjects();
  const [isAdding, setIsAdding] = useState(false);
  const add = (
    <Button look="primary" onClick={() => setIsAdding(true)}>
      New project
    </Button>
  );

  return (
    <Screen title="Projects" actions={!isAdding && add}>
      {isAdding && <ProjectForm onDone={() => setIsAdding(false)} />}
      <PagedList pages={projects} empty="No projects yet. Create the first one to start.">
        {(project) => <ProjectRow project={project} />}
      </PagedList>
    </Screen>
  );
}
