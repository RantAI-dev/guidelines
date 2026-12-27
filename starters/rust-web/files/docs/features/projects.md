# Projects

A tenant keeps its work in named projects, and archives the ones it is done with.

- Where: Menu > Projects
- Shortcut: none
- Spec: none
- Flow: verify/projects.spec.ts

## Must be true

- Creating a project with a new name puts it at the top of the list.
- A name that is empty, only spaces, or longer than 120 characters is refused beside the field.
- A name the tenant already uses is refused, also when that project is archived.
- An archived project stays in the list, says so, and cannot be renamed.
- Only an admin archives; a member who tries is told that they may not.
- Nobody sees a project of another tenant.

## States to capture

- The list with rows, empty, loading and failed. The form with a field error and with a conflict.
