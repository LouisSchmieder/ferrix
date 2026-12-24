# Accessibility

Everyone should be able to use Ferrix. The user interface aims at level AA of the [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/). Ferrix is at its very beginning, so this page describes goals and how they are tested, not a finished state.

## Goals

- Everything can be done with the keyboard alone, and the focus is always visible.
- Screen readers get a name for every control, and the help and error texts of a field together with it.
- Colour is never the only sign of a status: a text says the same.
- Besides the standard theme there is one with high contrast, each in light and dark.
- Pages fit a width of 360px without scrolling sideways.
- Forms work without JavaScript.

## Tests

Every pull request that affects the user interface is tested in Chromium, Firefox and WebKit:

- [axe](https://github.com/dequelabs/axe-core) checks every example in the [design book](https://louisschmieder.github.io/ferrix/) in both themes, light and dark.
- Further tests cover the keyboard and narrow screens.

## Limits

Automatic tests find only part of all barriers, and axe checks the components in the design book, but not yet every page of Ferrix itself. Ferrix has not been audited, and nobody has tested it systematically with screen readers or together with people with disabilities.

Ferrix does not accept issues from outside before v1.0, as [CONTRIBUTING.md](CONTRIBUTING.md) says. That includes reports of barriers for now.
