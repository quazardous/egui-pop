---
egui-pop-hooks: major
egui-pop-api: major
egui-pop-core: major
egui-pop-viewport: major
egui-pop-i18n: major
egui-pop-platform: major
egui-pop-views: major
egui-pop-editors: major
egui-pop-imaging: major
egui-pop-agent: major
egui-pop-test: major
egui-pop: major
---

egui-pop moves to bus-contract 1 (from 0.5) with its capability crates
at 0.3, bus-kernel 0.4 and egui_stack 0.32.1. bus-contract 1.0 is the API
of 0.5 declared stable, so no code changes; but the crates re-export or
take the contract's types, so an application moves its own
`bus-contract` to `"1"` and `bus-contract-defer`, `-timings`, `-journal`
and `-crossing` to `"0.3"` together with egui-pop, or Cargo pulls two
contract versions whose traits do not match.

egui_stack 0.32.1 judges a drop onto an existing floating window by the
target window, so dropping a tab onto a detached window works again.
