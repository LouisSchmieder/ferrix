# Roadmap

This page holds the order of the milestones and the direction after v1. The epics, with their goal, dependencies, "Done when" and progress, live in [GitHub issues](https://github.com/LouisSchmieder/ferrix/issues?q=is%3Aissue+label%3Aepic) and nowhere else.

Milestones are worked through in order. There are no dates; after M1 we know the real pace.

| Milestone | Result |
|---|---|
| [M0 Foundation](https://github.com/LouisSchmieder/ferrix/milestone/1) | The riskiest technical assumption is tested |
| [M1 Git hosting](https://github.com/LouisSchmieder/ferrix/milestone/2) | The Ferrix repository lives on Ferrix |
| [M2 Merge requests](https://github.com/LouisSchmieder/ferrix/milestone/3) | A team can review and merge code |
| [M3 Cockpit](https://github.com/LouisSchmieder/ferrix/milestone/4) | Pipeline results are visible in the merge request |
| [M4 Ready for others](https://github.com/LouisSchmieder/ferrix/milestone/5) | v1.0 |

M1 is the largest milestone, because SSH and strong authentication were deliberately moved there. Our own instance stays in a private network until M4 is complete.

## Working with epics

- An epic is an issue with the label `epic`. Its dependencies are "blocked by" relations.
- Shortly before an epic starts, it is broken into tickets, which become its sub-issues.
- An epic is closed when everything under "Done when" is met.
- Changing the goal or "Done when" of an epic is the maintainer's decision. If it changes the scope of v1 or the architecture, the matching document or ADR changes first, through a pull request.

## After v1

In this order, each to be planned in detail when its turn comes:

1. **Email:** notifications and password reset over SMTP
2. **Issues:** title, text, labels, comments, closing through merge requests
3. **Central identities:** OIDC first, then LDAP, SAML and SCIM; custom roles and mapping of provider groups to roles
4. **S3 and Git LFS:** S3-compatible storage for blobs, and LFS on top of it
5. **GitLab-compatible CI:** starts with the research named in ADR-0001; needs item 4
6. **Custom widgets:** projects define their own widgets and rules such as "coverage must not drop"
7. **Forks and public projects:** including protection against abuse
8. **Merge trains:** needs item 5
9. **Several instances:** Git storage service and multi-node operation

Optional, when there is demand: OpenSSH in front of Ferrix, automatic certificates through ACME, moving projects between groups, further UI languages.
