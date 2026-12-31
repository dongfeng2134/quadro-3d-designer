# QUADRO Domain Glossary

| Original term | Meaning | Rust name |
| --- | --- | --- |
| `Design` | Complete persisted design containing all object collections | `Design` |
| `Tube` | Straight or curved tube segment anchored at a connector | `Tube` |
| `Connector` | Ball joint at a tube endpoint or corner socket | `Connector` |
| `Panel` | Four-corner panel between tube boundaries | `Panel` |
| `Slide` | Slide derived from a top tube and a vertical handle tube | `Slide` |
| `Corner` | 45-degree rigid stub from a joint connector to a socket connector | `Corner` |
| `Bridge` | Hanging deck between two parallel tubes | `Bridge` |
| connected assembly | Every object reachable through shared model geometry | `MoveClosure` |
| QDF units | QDF coordinate unit equal to 0.1 cm | `QdfUnit` |
| scene units | Three.js/wgpu display unit where 1000 QDF units equal 1 | `SceneUnit` |
| selection candidate | Representative 3D points used for marquee selection | `SelectionCandidate` |
| snap step | Translation grid step; baseline default is 100 QDF units (10 cm) | `SnapStep` |

