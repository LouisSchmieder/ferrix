# Ferrix

Ferrix hosts Git repositories and brings review and pipeline results together in the merge request.

## Organisation

**Instance**:
One running installation of Ferrix with its own users, groups and projects.
_Avoid_: Server, tenant

**Group**:
A named container for projects and other groups. Groups nest.
_Avoid_: Namespace, organisation, team

**Project**:
One Git repository together with its merge requests, reports, members and settings. It belongs to exactly one group.
_Avoid_: Repo (when the whole project is meant)

**Repository**:
Only the Git data of a project.

**Instance setting**:
A value that an instance admin changes while Ferrix runs, such as the minimum length of passwords.
_Avoid_: Feature toggle, option, configuration

**Configuration**:
The values an operator sets before Ferrix starts, such as the address of the database.
_Avoid_: Settings

**Visibility**:
Who can read without being a member: nobody (**private**) or every signed-in user (**internal**).

## Background work

**Event**:
A stored record that something happened, such as a push. It is written together with the change it describes.
_Avoid_: Message, notification

**Subscriber**:
A part of Ferrix that reacts to a kind of event.
_Avoid_: Listener, consumer

**Job**:
A unit of work that Ferrix does in the background and repeats after a failure.
_Avoid_: Task; CI job (that work belongs to the external CI system)

## People and access

**User**:
A person with an account on the instance.
_Avoid_: Account, member (when no group or project is meant)

**Identity**:
One way for a user to prove who they are, such as a local password or an external provider. A user can have several.

**Invitation**:
A link that lets one person become a user. It works once.
_Avoid_: Registration, sign-up

**Session**:
The time a user stays signed in with one browser, until they sign out, it expires or it is ended.
_Avoid_: Login

**Block**:
A temporary refusal of sign-in attempts from a client address, for one username or for all, after too many failures.
_Avoid_: Ban, lock

**Audit log**:
The lasting record of who did what in security matters, for instance admins.
_Avoid_: Event (that triggers work and is deleted sooner), log (that is the technical output)

**Member**:
A user who holds a role in a group or project.

**Role**:
A named bundle of permissions: **Reader**, **Developer** or **Maintainer**.

**Permission**:
A single allowed action, such as "change protected branches".
_Avoid_: Right, access level

**Effective role**:
The highest role a user holds on a project or on any group above it.

**Instance admin**:
A user who manages the instance itself.
_Avoid_: Owner, root

**Personal access token**:
A credential that acts as a user, limited in scope and time.

**Project token**:
A credential that belongs to a project and to no person, meant for CI systems and integrations.
_Avoid_: Bot user, deploy token

## Merge requests

**Merge request** (MR):
A proposal to bring a source branch into a target branch of the same project.
_Avoid_: Pull request

**Discussion**:
A thread of comments on a merge request, optionally tied to a line, that is open or resolved.

**Approval**:
A reviewer's consent to the current state of a merge request.

**Protected branch**:
A branch with rules about who may change it and what a merge into it requires.

**Merge rule**:
One condition that must hold before a merge into a protected branch.

## Pipeline results

**Commit status**:
A named state (pending, success, failure) that an external system reports for a commit. It can block a merge.
_Avoid_: Check, build status

**Report**:
A structured result uploaded for a commit, identified by commit, type and name. It never blocks a merge.
_Avoid_: Artifact

**Widget**:
The display of one kind of report inside a merge request.

**Baseline**:
The report on the target branch that a merge request's report is compared with.

## Appearance

**Theme**:
A named set of colours for the whole user interface. Every theme has a light and a dark variant.
_Avoid_: Skin, colour scheme

**Mode**:
The setting that selects the variant of the theme: **light**, **dark** or **system**, which follows the user's device.
_Avoid_: Theme (when light or dark is meant)

**Component**:
A reusable building block of the user interface, such as a button or a dialog.
_Avoid_: Widget (that shows a report)

**Design book**:
The website that shows every component with its variants and states, separate from any instance.
_Avoid_: Storybook (that is a tool Ferrix does not use), style guide

**Example**:
One component in one variant or state, as shown in the design book.
_Avoid_: Story

## Translations

**Language**:
A language of the user interface, with one translation file. English defines the keys and is the only language in release builds.
_Avoid_: Locale, except for the type `Locale` that `leptos_i18n` generates

**Translation file**:
The texts of one language under their translation keys, such as `en.json`.

**Translation key**:
The name under which every language holds the same text, such as `product_name`.

**Pseudo-language**:
A language generated from the English texts that accents every letter, brackets each text and makes it longer, so that hard-coded and cut-off texts stand out. Only development and test builds contain it.
_Avoid_: Fake language, test locale

**Island texts**:
The translated texts that an island gets from the server as a single prop: one struct per island, named after it, such as `PipelineTexts`.
