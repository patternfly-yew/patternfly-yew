# Icons generator

Generate Icons from the set of icons listed on the PatterFly website.

Source: https://raw.githubusercontent.com/patternfly/patternfly-org/595e6a2a83/packages/documentation-site/patternfly-docs/content/foundations-and-styles/styles/iconography/icons.js

NOTE: This is the last version of the list using Font Awesome and PatternFly icon font classes. Newer
versions (starting with patternfly-org commit `67bd6bb967`) switched to the Red Hat UI (`rh-ui-*`)
icons, which are only available as SVG (through `@patternfly/react-icons`), and have no CSS classes
the generator could use.

Fixes for wrong names in the upstream list go into `NAME_FIXES` of `generate.mjs`, missing icons go
into `icons.manual.mjs`. Keep `icons.mjs` an unmodified copy of the upstream file.

## Update

* Fetch a new version of the description

  ```shell
  curl -sSL https://raw.githubusercontent.com/patternfly/patternfly-org/595e6a2a83/packages/documentation-site/patternfly-docs/content/foundations-and-styles/styles/iconography/icons.js -o icons.mjs
  ```

* Convert file

  ```shell
  node ./generate.mjs > ../../src/icon/generated.rs
  ```

* `rustfmt` the file

  ```shell
  rustfmt --edition 2024 ../../src/icon/generated.rs
  ```
