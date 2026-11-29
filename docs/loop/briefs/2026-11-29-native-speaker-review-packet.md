# Native-speaker pt-BR review packet — post-alpha string delta

- Status: PREPARED 2026-11-29; **human native-speaker review still open**.
- Scope: `bc4d642f` (v0.1.0-alpha.1) → `85bc2c381f40`.
- Delta: **97 added keys, 0 changed keys**. Full `parent.attribute` paths preserved.
- Placeholder parity: **97/97 pass**; mismatches: none.
- Machine key/placeholder checks are not a translation-quality verdict.

## Review protocol

For every row, check natural pt-BR, grammar, consistency with existing terminology, placeholders, punctuation, truncation/layout risk, and whether the English technical term should remain untranslated. Record edits separately under the normal kill-lock and review path. Do not mark the human gate complete from this packet alone.

## 09d01fbd	feat(vector): export vector layers as SVG (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.export-failed` | SVG export failed: { $error } | Falha ao exportar SVG: { $error } | [ ] |
| `vector.export-saved` | Exported { $path } | Exportado { $path } | [ ] |
| `vector.export-svg` | Export SVG | Exportar SVG | [ ] |

## 0b5cb72d	feat(vector): rasterize live vector layers (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `layers.vector-refused` | Vector raster refused: { $error } | Rasterização vetorial recusada: { $error } | [ ] |

## 0d1b6ad7	K5b: bounded SVG-to-vector import (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.import-failed` | SVG import failed: { $error } | Falha ao importar SVG: { $error } | [ ] |
| `vector.import-svg` | Import SVG | Importar SVG | [ ] |
| `vector.imported-default` | Imported path | Caminho importado | [ ] |

## 11c4359d	fix(umber): D2 cage contract alignment — corrected DoD, v1-origin test assertion, named lerp-parity test, vec4 alignment test, combo tooltip (cross-review D2 MEDs/LOW) (2 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.cage-method` | Cage method | Método de gaiola | [ ] |
| `bakes.cage-method-hint` | Inflate raycasts normals, Shrinkwrap closest point, Manual implicit cage. | Inflate: raycast nas normais. Shrinkwrap: ponto próximo. Manual: implícita. | [ ] |

## 1839de83	K6b: add stroke cap options (4 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.stroke-cap` | Stroke cap | Ponta do contorno | [ ] |
| `vector.stroke-cap-butt` | Butt | Reta | [ ] |
| `vector.stroke-cap-round` | Round | Redonda | [ ] |
| `vector.stroke-cap-square` | Square | Quadrada | [ ] |

## 29a02f9a	feat(vector): K7a multi-path SVG import (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `ctx-rail.vector` | Vector | Vetor | [ ] |
| `vector.imported` | Imported as vector layer { $id } | Importado como camada vetorial { $id } | [ ] |
| `vector.imported-many` | Imported { $count } vector layers | { $count } camadas vetoriais importadas | [ ] |

## 35097df5	feat(umber): D4 ID sources multi-source bake (kill razul-d4-id-sources) (12 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.id-blend-mode` | Blend mode | Modo de mesclagem | [ ] |
| `bakes.id-blend-mode-additive` | Additive | Aditivo | [ ] |
| `bakes.id-blend-mode-max` | Max | Máximo | [ ] |
| `bakes.id-blend-mode-replace` | Replace | Substituir | [ ] |
| `bakes.id-source-id-map` | ID map | Mapa de ID | [ ] |
| `bakes.id-source-manual` | Manual | Manual | [ ] |
| `bakes.id-source-mask` | Mask | Máscara | [ ] |
| `bakes.id-source-material` | Material | Material | [ ] |
| `bakes.id-source-triangle` | Triangle | Triângulo | [ ] |
| `bakes.id-source-weight` | Weight | Peso | [ ] |
| `bakes.id-sources` | ID sources | Fontes de ID | [ ] |
| `bakes.map-id-multi` | ID Multi | ID Multi | [ ] |

## 35b29187	docs(umber): displacement preview design brief (next-steps item 8) (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `overlays.displacement` | Displacement preview | Prévia de deslocamento | [ ] |
| `overlays.displacement-hint` | Displace vertices along normals by baked height. Needs height texture. | Desloca vértices por altura assada nas normais. Precisa textura de altura. | [ ] |
| `overlays.displacement-strength` | Strength | Intensidade | [ ] |

## 46d4bff5	feat(umber-core): vector layer data model (K1 of the path-tool vector wave — LayerKind::Vector + serde-additive Layer.vector, Fill precedent) (2 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `history.op-add-vector` | Add vector layer | Adicionar camada de vetor | [ ] |
| `layers.kind-vector` | vector | vetor | [ ] |

## 4bdc1e69	D4 ID sources: multi-source ID bake (Triangle/Material/IdMap/Manual) with weights, masks, blend modes (Additive/Max/Replace). CPU reference + GPU shader + panel UI + BakeSync persistence + i18n keys. Battery: 596 lib tests pass, 9 GPU tests fail pre-existing (wgpu_binding_array unsupported in lavapipe). (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.id-max-sources` | Max 8 sources | Máx. 8 fontes | [ ] |

## 4cf46062	feat(theme): brightness and accent matrix (9 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `prefs.accent` | Accent | Acento | [ ] |
| `setup.accent-amber` | Amber | Âmbar | [ ] |
| `setup.accent-azure` | Azure | Azul | [ ] |
| `setup.accent-crimson` | Crimson | Carmesim | [ ] |
| `setup.accent-cyan` | Cyan | Ciano | [ ] |
| `setup.accent-ember` | Ember | Brasa | [ ] |
| `setup.accent-verdant` | Verdant | Verde | [ ] |
| `setup.accent-violet` | Violet | Violeta | [ ] |
| `setup.theme-dim` | Dim | Intermediário | [ ] |

## 4e3df3ec	feat(export): make outputs transactional and add EXR16F and PSD (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `export.psd` | Layered PSD (.psd) | PSD em camadas (.psd) | [ ] |

## 533560e8	feat(umber): D2 auto-cage — CPU cage generator + GPU cage buffer in transfer bake (kill razul-d2-auto-cage) (5 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.auto-cage` | Auto cage | Gaiola automática | [ ] |
| `bakes.auto-cage-hint` | Automatically generate cage from high/low mesh pair using selected method. | Gerar automaticamente gaiola do par de malhas alta/baixa usando o método selecionado. | [ ] |
| `bakes.cage-method-inflate` | Inflate (raycast along normals) | Inflate (raycast ao longo das normais) | [ ] |
| `bakes.cage-method-manual` | Manual (implicit cage only) | Manual (apenas gaiola implícita) | [ ] |
| `bakes.cage-method-shrinkwrap` | Shrinkwrap (closest point) | Shrinkwrap (ponto mais próximo) | [ ] |

## 58f9e160	feat(vector): K6d dash patterns (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.stroke-dash-offset` | Dash offset | Deslocamento do tracejado | [ ] |

## 663632c0	feat(picker): add all-channel material picking (4 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `uv.all-channels` | All channels | Todos os canais | [ ] |
| `uv.pick-applied-count` | Picked { $count } channels into new fill layers | { $count } canais amostrados para novas camadas de preenchimento | [ ] |
| `uv.pick-failed` | Material pick failed: could not read { $channel } | Falha ao amostrar material: não foi possível ler { $channel } | [ ] |
| `vector.fill` | Fill | Preenchimento | [ ] |

## 68cbf388	feat(vector): K6c stroke join options (4 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.stroke-join` | Stroke join | Junção do contorno | [ ] |
| `vector.stroke-join-bevel` | Bevel | Chanfro | [ ] |
| `vector.stroke-join-miter` | Miter | Miter | [ ] |
| `vector.stroke-join-round` | Round | Redonda | [ ] |

## 6ef03194	feat(assets): add mesh browser category (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `assets.meshes` | Meshes | Malhas | [ ] |

## 7372aa53	K6a: add even-odd vector fill (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.fill-rule` | Fill rule | Regra de preenchimento | [ ] |
| `vector.fill-rule-evenodd` | Even-odd | Par-ímpar | [ ] |
| `vector.fill-rule-nonzero` | Nonzero | Não zero | [ ] |

## 752bc991	feat(umber): D5 ground plane bake (kill razul-d5-ground-plane) + lint debt fixup from D4/D5 claws (10 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.ground-plane` | Ground plane | Plano de chão | [ ] |
| `bakes.ground-plane-height` | Height offset | Deslocamento de altura | [ ] |
| `bakes.ground-plane-hint` | Generated plane beneath the scene for AO, height, and ID bakes. | Plano gerado abaixo da cena para bakes de AO, altura e ID. | [ ] |
| `bakes.ground-plane-map-ao` | AO | AO | [ ] |
| `bakes.ground-plane-map-height` | Height | Altura | [ ] |
| `bakes.ground-plane-map-id` | ID | ID | [ ] |
| `bakes.ground-plane-maps` | Maps | Mapas | [ ] |
| `bakes.ground-plane-size` | Size | Tamanho | [ ] |
| `bakes.ground-plane-subdivs` | Subdivisions | Subdivisões | [ ] |
| `bakes.show-ground-plane` | Show ground plane | Mostrar plano de chão | [ ] |

## 803d6a35	feat(vector): expose miter limit in properties panel (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.stroke-miter-limit` | Miter limit | Limite de miter | [ ] |

## 98fdbb80	feat(vector): edit vector paths on the UV canvas (2 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `history.op-set-vector` | Edit vector path | Editar caminho vetorial | [ ] |
| `uv.vector-edit-hint` | Vector: click add · right-click delete · C close · Shift/Alt collapsed handles | Vetor: clique adiciona · direito apaga · C fecha · Shift/Alt alças recolhidas | [ ] |

## a4373c51	feat(vector): add vector property widgets (5 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.closed` | Closed path | Caminho fechado | [ ] |
| `vector.none` | No vector layers. | Nenhuma camada vetorial. | [ ] |
| `vector.section` | Vector | Vetor | [ ] |
| `vector.stroke-color` | Stroke color | Cor do contorno | [ ] |
| `vector.stroke-width` | Stroke width | Largura do contorno | [ ] |

## aa1f5903	feat(umber): replay-exact opt-in toggle (kill razul-replay-toggle) (2 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `settings.replay-exact` | Replay exact | Replay exato | [ ] |
| `settings.replay-exact-hint` | Undo/redo and crash recovery replay pixel-identically when on. Default off. | Desfazer/refazer e recuperação repetem pixel a pixel quando ligado. Desligado por padrão. | [ ] |

## c499255f	feat(umber): D3 opacity baker (kill razul-d3-opacity-baker) (7 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.map-opacity` | Opacity | Opacidade | [ ] |
| `bakes.opacity-invert` | Invert | Inverter | [ ] |
| `bakes.opacity-source` | Opacity source | Fonte de opacidade | [ ] |
| `bakes.opacity-source-cavity` | Cavity (AO) | Cavidade (AO) | [ ] |
| `bakes.opacity-source-id` | ID map | Mapa de ID | [ ] |
| `bakes.opacity-source-manual` | Manual | Manual | [ ] |
| `bakes.opacity-strength` | Strength | Força | [ ] |

## c5909efe	feat(umber): quick-mask undo — one step per mask stroke / ID click (ROADMAP 234 follow-up; filter-op stack precedent) (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `history.op-quick-mask` | Quick mask | Máscara rápida | [ ] |

## d874fa54	feat(export): OBJ material and MTL round-trip (1 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `export.obj` | OBJ + MTL | OBJ + MTL | [ ] |

## db5c30f1	fix(gui): label glyph-only controls (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `bakes.id-source-remove` | Remove ID source | Remover fonte de ID | [ ] |
| `layers.move-down` | Move layer down | Mover camada para baixo | [ ] |
| `layers.move-up` | Move layer up | Mover camada para cima | [ ] |

## ee586d61	fix(ui): close late accessibility and layout findings (3 keys)

| Key | English | Current pt-BR | Review |
|---|---|---|---|
| `vector.stroke` | Stroke | Contorno | [ ] |
| `vector.stroke-dash` | Dash pattern | Padrão de tracejado | [ ] |
| `vector.stroke-dash-solid` | Solid | Linha contínua | [ ] |
