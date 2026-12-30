# Umber UI strings — pt-BR (Português do Brasil).
#
# Vocabulary follows pt-BR 3D-software usage, not literal translation:
# "Viewport", "Wireframe", "Bake" and "Assets" stay as the loanwords
# Brazilian artists use; "Malha" (mesh), "Camadas", "Grade" and "Grafo"
# are the established translations (Blender pt-BR). Labels are sentence
# case (pt-BR UI convention), not English title case. Keys missing here
# fall back to en-US.ftl.

## Barra de menus

menu =
    .file = Arquivo
    .edit = Editar
    .view = Exibir
    .help = Ajuda
    .open-mesh = Abrir malha…
    .open-project = Abrir projeto…
    .recent = Abrir recente
    .recent-empty = Nenhum projeto recente ainda.
    .recent-missing = Esta pasta não está acessível agora (movida, apagada ou em uma unidade desconectada).
    .recent-clear = Limpar recentes
    .revert = Reverter para o salvo
    .revert-unsaved = O projeto nunca foi salvo, então não há para onde reverter.
    .revert-clean = Nenhuma edição não salva para descartar.
    .revert-confirm-title = Reverter para o salvo?
    .revert-confirm-body = Isto descarta todas as edições desde o último salvamento e recarrega o projeto do disco.
    .window = Janela
    .panels = Painéis
    .reset-layout = Redefinir layout
    .about-copy = Copiar para a área de transferência
    .about-close = Fechar
    .save-project = Salvar projeto…
    .export-png = Exportar mapa pintado (PNG)…
    .load-environment = Carregar ambiente…
    .perf-hud = Mostrar HUD de desempenho
    .perf-hud-unavailable = O HUD de desempenho requer --features perf
    .wireframe = Mostrar wireframe (W)
    .grid = Mostrar grade (G)
    .gizmo = Mostrar gizmo de eixos
    .frame-mesh = Enquadrar malha (F)
    .hide-excluded = Ocultar geometria excluída (máscara)
    .about = Sobre o Umber
    .shortcuts = Atalhos de Teclado
    .close-project = Fechar Projeto
    .show-log = Mostrar Log
    .show-log-failed = Não foi possível abrir o log { $path }: { $error }

## Títulos dos painéis

panel =
    .viewport = Viewport
    .uv-view = UV 2D
    .layers = Camadas
    .properties = Propriedades
    .assets = Assets
    .history = Histórico
    .texture-sets = Conjuntos de texturas
    .bakes = Bakes
    .export = Exportação
    .graph = Grafo
    .display = Exibição

## Properties context rail (g2-properties-context)

ctx-rail =
    .brush = Pincel
    .layer = Camada
    .fill = Preenchimento
    .vector = Vetor
    .mask = Máscara
    .texture-set = Conjunto de texturas
    .search-hint = Pesquisar propriedades…

## Botões principais

button =
    .bake = Fazer bake
    .export = Exportar
    .evaluate = Avaliar
    .save = Salvar
    .save-as = Salvar como…
    .reset = Redefinir
    .choose = Escolher…
    .add = Adicionar

## Mensagens de status

status =
    .pen-windows-ink = Caneta (Windows Ink)
    .pen-wintab = Caneta (WinTab)
    .pen-wayland = Tablet (Wayland)
    .pen-x11 = Caneta (X11)
    .pen-mouse = Mouse (reserva)
    .baking = { $count ->
        [one] Fazendo bake de { $count } mapa…
       *[other] Fazendo bake de { $count } mapas…
    }
    .plugins = { $loaded ->
        [one] { $loaded } plugin carregado
       *[other] { $loaded } plugins carregados
    }, { $failed } com falha
    .uv = UV
    .tile = Tile
    .pen = Caneta
    .paint-memory = Memória de pintura
    .fps = fps

## Configurações

settings =
    .language = Idioma
    .replay-exact = Replay exato
    .replay-exact-hint = Desfazer/refazer e recuperação repetem pixel a pixel quando ligado. Desligado por padrão.

## Fragmentos compartilhados

common =
    .none = nenhum
    .out-dir = Saída: { $dir }

## Shell do app: painéis provisórios, filtros dos diálogos de arquivo

shell =
    .assets-placeholder = Assets / prateleira (Onda 4+)
    .texture-sets-placeholder = Conjuntos de texturas (Onda 2)
    .filter-environment = Ambiente
    .filter-meshes = Malhas
    .new = Novo
    .new-confirm-title = Alterações não salvas
    .new-confirm-body = O projeto tem edições não salvas. Salvar primeiro, ou descartar e recomeçar?
    .new-confirm-save = Salvar…
    .new-confirm-discard = Descartar
    .new-confirm-cancel = Cancelar
    .hide-ui = Ocultar interface
    .maximize = Maximizar área
    .show-ui = Mostrar interface

    .tip-new = Começar um novo projeto vazio (não salvo; o atual permanece no disco se foi salvo)
    .open = Abrir…
    .tip-open-mesh = Carregar uma malha para pintar (ou soltar uma na viewport)
    .undo = Desfazer
    .redo = Refazer
    .wireframe = Wireframe
    .grid = Grade
    .view-lit = Iluminado
    .view-other = Sem luz / prévia
    .tip-view-cycle = Alternar entre sombreamento iluminado e sem luz (V)
    .mask = Máscara
    .invert-mask = Inverter
    .hero-title = Solte uma malha aqui para começar a pintar
    .hero-release = Solte para carregar a malha
    .hero-hint = ou use Abrir malha… na barra de ferramentas ou no menu Arquivo
    .hero-formats = Suportados:

## Configuração rápida do primeiro uso (plano de GUI g5-first-run)

setup =
    .title = Configuração rápida
    .intro = Algumas escolhas antes da primeira pincelada. Todas ficam em Preferências depois.
    .language = Idioma
    .theme = Tema
    .theme-follow-os = Seguir o sistema
    .theme-light = Claro
    .theme-dark = Escuro
    .theme-dim = Intermediário
    .theme-high-contrast = Alto contraste
    .accent-ember = Brasa
    .accent-amber = Âmbar
    .accent-azure = Azul
    .accent-verdant = Verde
    .accent-violet = Violeta
    .accent-crimson = Carmesim
    .accent-cyan = Ciano
    .navigation = Navegação do mouse
    .keymap = Mapa de teclas
    .tablet = Mesa digitalizadora
    .tablet-live = Caneta detectada — a pressão está ativa.
    .tablet-pressure = Pressão:
    .tablet-none = Nenhuma caneta detectada. Mouse e toque continuam pintando.
    .finish = Concluir
    .skip = Pular

## Cartão inicial (plano de GUI g5-home-screen)

home =
    .new-project = Novo projeto
    .open-project = Abrir…
    .open-tip = Abrir um projeto .umber salvo (ou clique duas vezes no espaço vazio)
    .open-mesh = Abrir malha…
    .open-mesh-tip = Carregar uma malha para pintar (ou soltar uma na viewport)
    .recent = Projetos recentes
    .recent-remove = Remover dos recentes
    .recent-clear = Limpar todos os recentes
    .recover = Recuperar a última sessão
    .recover-tip = O Umber fechou sem salvar da última vez. Abra a cópia salva automaticamente desse trabalho.
    .browse-assets = Explorar materiais iniciais
    .browse-assets-tip = Abre o painel Assets com os pincéis, materiais, máscaras e mapas de ambiente iniciais empacotados

## Painel de conjuntos de texturas

texturesets =
    .set = Conjunto de texturas
    .toggle-visible = Alternar visibilidade deste conjunto
    .show-all = Mostrar todos
    .hide-all = Ocultar todos
    .invert = Inverter
    .resize-confirm = Redimensionar { $set } de { $from } para { $to }? Isso apaga a tela do conjunto e o histórico de desfazer dos traços.
    .resize-apply = Redimensionar
    .resize-cancel = Cancelar
    .size = Tamanho do alvo de pintura
    .resize-clears = Mudar o tamanho do conjunto selecionado limpa a tela dele e o histórico de traços, e redefine sua máscara rápida. Isso é intencional.
    .inherit = Herdar a resolução do documento
    .inherit-short = Herdar
    .per-channel = Tamanhos por canal
    .channel-resize-clears = Redimensionar um canal limpa os tiles dele
    .channels = Canais
    .channels-hint = Adicione, renomeie ou remova canais declarados. Remover mantém os pixels pintados.
    .channel-base-color = baseColor é o canal base do conjunto: não pode ser renomeado nem removido.
    .channel-rename = Renomear o canal (pressione Enter ou clique fora para aplicar)
    .channel-remove = Remover
    .channel-remove-hint = Remover este canal da declaração do conjunto
    .channel-remove-confirm = Remover o canal { $channel } de { $set }? Os pixels pintados permanecem e continuam editáveis em Tamanhos por canal.
    .channel-remove-apply = Remover canal
    .channel-remove-cancel = Manter canal
    .tile-count-one = 1 tile
    .tile-count-other = { $count } tiles
    .channel-add-name = Novo canal
    .channel-add = Adicionar canal
    .kind-color = Cor (sRGB)
    .kind-data = Dados (linear)
    .channel-error-empty = O nome do canal não pode ficar vazio.
    .channel-error-duplicate = Já existe um canal chamado { $name }.
    .channel-error-invalid = { $name } não é um nome de canal válido (sem barras, dois-pontos ou caracteres reservados).
    .channel-error-unknown = Nenhum canal chamado { $name }.
    .channel-error-base-color = O canal baseColor não pode ser renomeado nem removido.
    .channel-error-busy = Termine o traço antes de renomear um canal.
    .channel-error-plane-exists = Este conjunto já tem pixels pintados em { $name }; renomeie esse canal primeiro.
    .channel-error-case-only = { $name } tem pixels pintados, então seu nome não pode mudar só entre maiúsculas e minúsculas.
    .no-paint = Sem sessão de pintura — o alvo da GPU está indisponível.

## Painel de bakes

bakes =
    .high-group = Alta resolução
    .high-none = Nenhuma malha de alta resolução
    .cage-front = Gaiola à frente
    .cage-back = Gaiola atrás
    .auto-cage = Gaiola automática
    .auto-cage-hint = Gerar automaticamente gaiola do par de malhas alta/baixa usando o método selecionado.
    .cage-method = Método de gaiola
    .cage-method-inflate = Inflate (raycast ao longo das normais)
    .cage-method-shrinkwrap = Shrinkwrap (ponto mais próximo)
    .cage-method-manual = Manual (apenas gaiola implícita)
    .cage-method-hint = Inflate: raycast nas normais. Shrinkwrap: ponto próximo. Manual: implícita.
    .bake-from-high = Bake da alta
    .transfer-normal = Transferir normal
    .transfer-height = Transferir altura
    .map-ao = Oclusão de ambiente
    .map-curvature = Curvatura
    .map-thickness = Espessura
    .map-position = Posição
    .map-world-normal = Normal em espaço de mundo
    .map-id = ID
    .map-id-multi = ID Multi
    .map-bent-normal = Normal dobrada
    .map-height-transfer = Altura (transferência da malha alta)
    .map-opacity = Opacidade
    .no-mesh = Nenhuma malha carregada — abra uma malha para fazer bake.
    .no-gpu = Sem dispositivo de GPU — o bake precisa do dispositivo wgpu.
    .resolution = Resolução
    .rays = Raios
    .dilation = Dilatação
    .margin = Tipo de margem
    .margin-extend = Estender
    .margin-adjacent = Faces adjacentes
    .margin-hint = Como a largura da dilatação é preenchida: Estender repete a borda de cada ilha; Faces adjacentes primeiro copia os texels através de cada costura UV a partir da face vizinha, depois estende o resto.
    .select-map = Selecione ao menos um mapa para o bake.
    .select-tile = Selecione ao menos um tile para o bake.
    .no-bake-yet = Nenhum bake ainda.
    .done = { $count ->
        [one] Bake de { $count } mapa concluído em { $ms } ms: { $files }
       *[other] Bake de { $count } mapas concluído em { $ms } ms: { $files }
    }
    .skipped-note = ignorados (a v1 só faz bake de AO por tile; os demais mapas só no tile 1001): { $pairs }
    .failed = Falha no bake: { $error }
    .worker-failed = Falha no bake: não foi possível iniciar o worker de bake: { $error }
    .map-skew = Skew (máscara de correção)
    .skew-threshold = Limite de skew
    .occluder = Escopo do oclusor
    .occluder-whole = Malha inteira
    .occluder-own = Apenas o conjunto assado
    .auto-rebake = Refazer o bake ao mudar
    .bake-all = Fazer bake de tudo
    .sets = Conjuntos de texturas:
    .select-set = Selecione ao menos um conjunto de texturas para o bake.
    .show-cage = Mostrar cage
    .log = Histórico de bakes
    .log-empty = Nenhum bake registrado ainda.
    .log-entry = [{ $time }] { $set } { $map } (tile { $tile }): { $ms } ms{ $warnings }
    .log-warnings = { $count ->
        [one] 1 texel com skew limitado
       *[other] { $count } texels com skew limitado
    }
    .skipped-skew-note = o skew só faz bake no tile 1001, tiles ignorados: { $tiles }
    .settings-group = Configurações
    .maps-group = Mapas
    .sync-group = Sincronizar configurações
    .sync-target = Configurações de
    .sync-target-panel = Este painel (não salvo)
    .group-member = { $set } (vinculado: { $group })
    .group-default-name = Grupo { $n }
    .copy-settings = Copiar configurações
    .paste-settings = Colar nos conjuntos marcados
    .copied = Configurações de bake de { $set } copiadas.
    .pasted = { $count ->
        [one] Configurações de bake coladas em 1 conjunto.
       *[other] Configurações de bake coladas em { $count } conjuntos.
    }
    .paste-empty = Nada copiado ainda: copie as configurações de um conjunto primeiro.
    .paste-refused = Colagem recusada: { $set } não tem o baker { $kind }. Marque esse mapa no destino primeiro.
    .link-sets = Vincular conjuntos marcados
    .linked = { $count } conjuntos vinculados como { $group }.
    .link-refused-few = Marque pelo menos dois conjuntos de texturas para vincular.
    .link-refused-member = { $set } já está vinculado em { $group }; desvincule-o primeiro.
    .unlink = Desvincular
    .unlinked = { $set } desvinculado: mantém sua própria cópia das configurações.
    .not-linked = { $set } não está em um grupo vinculado.
    .bake-group = Assar grupo
    .opacity-source = Fonte de opacidade
    .opacity-source-cavity = Cavidade (AO)
    .opacity-source-id = Mapa de ID
    .opacity-source-manual = Manual
    .opacity-strength = Força
    .opacity-invert = Inverter
    .id-sources = Fontes de ID
    .id-source-triangle = Triângulo
    .id-source-material = Material
    .id-source-id-map = Mapa de ID
    .id-source-manual = Manual
    .id-source-remove = Remover fonte de ID
    .id-source-weight = Peso
    .id-source-mask = Máscara
    .id-blend-mode = Modo de mesclagem
    .id-blend-mode-additive = Aditivo
    .id-blend-mode-max = Máximo
    .id-blend-mode-replace = Substituir
    .id-max-sources = Máx. 8 fontes
    .ground-plane = Plano de chão
    .ground-plane-size = Tamanho
    .ground-plane-height = Deslocamento de altura
    .ground-plane-subdivs = Subdivisões
    .ground-plane-maps = Mapas
    .ground-plane-map-ao = AO
    .ground-plane-map-height = Altura
    .ground-plane-map-id = ID
    .show-ground-plane = Mostrar plano de chão
    .ground-plane-hint = Plano gerado abaixo da cena para bakes de AO, altura e ID.

## Painel de exportação

export =
    .no-mesh = Nenhuma malha carregada — abra uma malha para exportar.
    .no-gpu = Sem dispositivo de GPU — a exportação precisa do dispositivo wgpu.
    .preset = Predefinição
    .size = Tamanho
    .materialx = MaterialX (.mtlx)
    .usda = USD (.usda)
    .obj = OBJ + MTL
    .psd = PSD em camadas (.psd)
    .select-tile = Selecione ao menos um tile para exportar.
    .tile-badge = { $count ->
        [one] { $count } tile
       *[other] { $count } tiles
    }
    .source-painted = Fonte da Base Color: pintura{ $tiles } — o que você pintou é o que será exportado.
    .source-graph = Fonte da Base Color: nó { $node } do grafo{ $tiles } — a saída avaliada do painel.
    .source-flat-size = Fonte da Base Color: cor sólida provisória — o alvo de pintura é { $width } × { $height }, não o tamanho de exportação { $size } × { $size }.
    .source-flat-none = Fonte da Base Color: cor sólida provisória — nenhuma sessão de pintura ou saída de grafo ativa.
    .base-painted = pintura
    .base-graph = nó { $node } do grafo
    .base-flat = cor sólida provisória
    .base-none = Base Color: nenhuma
    .base = Base Color: { $source }
    .base-tiles = Base Color: { $source } ({ $tiles })
    .no-export-yet = Nenhuma exportação ainda.
    .done = { $count ->
        [one] { $count } saída exportada ({ $base }; bake { $bake-ms } ms, gravação { $write-ms } ms): { $files }
       *[other] { $count } saídas exportadas ({ $base }; bake { $bake-ms } ms, gravação { $write-ms } ms): { $files }
    }
    .skipped-output = { $file } (faltando { $maps })
    .skipped = ignoradas: { $outputs }
    .tiles-skipped = tiles ignorados (sem geometria de malha): { $tiles }
    .failed = Falha na exportação: { $error }

## Painel do grafo (lista, editor, linha de status)

graph =
    .trust-load = Confiar e carregar
    .view-canvas = Canvas
    .view-list = Lista
    .canvas-help = Arraste o espaço vazio para mover a vista, use a roda para zoom, arraste uma porta de saída até uma entrada para conectar, clique com o botão direito para adicionar; Delete remove a aresta selecionada.
    .output = Saída: { $node }
    .nodes = Nós
    .no-nodes = Nenhum nó ainda — adicione um abaixo.
    .add-node = Adicionar nó
    .remove-selected = Remover selecionado
    .undo = Desfazer
    .redo = Refazer
    .select-node = Selecione um nó para editar seus parâmetros.
    .node-title = Nó { $id }: { $def }
    .set-output = Definir como saída
    .edges = Arestas
    .edge = { $input } ← nó { $from }
    .edge-input = entrada
    .edge-from = de
    .add-edge = Adicionar aresta
    .anchor-layer = camada
    .anchor-channel = canal
    .anchor-none = sem camadas para vincular
    .no-output = Nenhuma saída ainda — clique em Avaliar.
    .uniform-output = Saída uniforme: { $value }
    .no-eval-yet = Nenhuma avaliação ainda.
    .loaded = Grafo carregado — clique em Avaliar.
    .loaded-unknown = { $count ->
        [one] Grafo carregado com { $count } tipo de nó desconhecido — clique em Avaliar.
       *[other] Grafo carregado com { $count } tipos de nó desconhecidos — clique em Avaliar.
    }
    .load-failed = Falha ao carregar o grafo: { $error }
    .empty = O grafo está vazio — adicione um nó primeiro.
    .no-output-node = Nenhum nó de saída — selecione um primeiro.
    .evaluated = { $count ->
        [one] { $count } nó avaliado em { $width }x{ $height }.
       *[other] { $count } nós avaliados em { $width }x{ $height }.
    }
    .eval-failed = Falha na avaliação: { $error }
    .save-material = Salvar como material
    .saved-material = Salvo como { $id } — edições futuras do grafo não propagam.
    .save-material-empty = Nada a salvar — o grafo está vazio.

## Canvas do grafo (editor de nós)

canvas =
    .empty-hint = Clique com o botão direito para adicionar um nó
    .add-node = Adicionar nó

## Nó de síntese de textura por exemplo (linha P1 do §4)

synth =
    .help = Síntese estocástica multirresolução a partir de uma imagem de exemplo. map_mode: 0 = Random Walk (preenche toda a tela), 1 = Inpaint (precisa de uma entrada `mask` conectada; os pixels não mascarados passam idênticos, byte a byte). tiling_mode: 0 = amostragem com recorte nas bordas, 1 = Tiled (amostragem com repetição, emenda perfeita nas bordas). randomness amplia o grupo de candidatos além do melhor único; seed torna o resultado reproduzível.

## Painel de exibição

display =
    .transform = Transformação
    .view = Vista
    .exposure = Exposição (EV)
    .gamma = Gama
    .preview = Prévia (rampa linear, 1 EV por amostra):
    .chain-identity = identidade (Raw, 0 EV, gama 1)
    .chain = exposição { $exposure } EV → { $view } → gama { $gamma }
    .live = Ativa no viewport 3D (passe da malha) e na vista UV (exibição da pintura) pela LUT de exibição da GPU.
    .rebuilding = Reconstruindo a LUT de exibição da GPU para o viewport 3D e a vista UV.
    .active-chain = Cadeia ativa: { $chain }. { $status }

## OCIO config adoption (Display panel section, §9 "in panel")
display-ocio =
    .title = OCIO / ACES
    .config = Configuração
    .space = Espaço de exibição
    .space-pick = Escolha um espaço de exibição
    .none = Apenas curvas embutidas
    .unavailable = OCIO indisponível nesta compilação — a biblioteca OCIO não foi compilada, então as configurações ACES 2.0 embutidas não podem carregar. As transformações fixas permanecem ativas.

## Pós-efeitos (seção do painel de exibição, §7 P1)

postfx =
    .title = Pós-efeitos
    .empty = Nenhum efeito — a cena vai direto para a transformação de exibição.
    .add = Adicionar efeito
    .dof = Profundidade de campo
    .bloom = Bloom
    .vignette = Vinheta
    .sharpen = Nitidez
    .tonemap = Mapeamento de tons
    .glare = Brilho
    .lens-flare = Reflexo de lente
    .chromatic-aberration = Aberração cromática
    .film-grain = Granulação de filme
    .knee = Joelho
    .decay = Decaimento
    .tint = Tom
    .center-x = Centro X
    .center-y = Centro Y
    .seed = Semente
    .grain-size = Tamanho do grão (px)
    .monochrome = Monocromático
    .focus = Distância de foco
    .aperture = Abertura
    .threshold = Limiar
    .intensity = Intensidade
    .radius = Raio (px)
    .strength = Força
    .softness = Suavidade
    .amount = Quantidade
    .mode = Curva
    .exposure = Exposição (EV)
    .mode-aces = ACES (ajustada)
    .mode-filmic = Fílmica
    .mode-reinhard = Reinhard
    .drag-hint = Arraste para reordenar
    .move-up = Mover para cima
    .move-down = Mover para baixo
    .remove = Remover efeito
    .summary = { $active } de { $total } efeitos ativos, aplicados de cima para baixo.
    .status-idle = Nada ativo: o viewport 3D desenha direto, sem passe fora da tela.
    .status-live = Ativa no viewport 3D: a cena é renderizada em linear fora da tela, passa por esta cadeia e depois pela transformação de exibição.
    .status-bypassed = Ignorada no viewport 3D: o modo de exibição atual mostra dados brutos, que dispensam pós-efeitos e a transformação de exibição.
    .session-only = Só nesta sessão (não é salva no projeto).

## Modos de exibição do viewport (§5 P0)

viewmode =
    .label = Modo de exibição
    .lit = Iluminado (V)
    .unlit = Sem iluminação (V)
    .solo = Canal solo…
    .mesh-preview = Prévia de mapa da malha…
    .channel = Canal
    .map = Mapa
    .basecolor = Cor base
    .emissive = Emissivo
    .roughness = Rugosidade
    .metallic = Metálico
    .ao = Oclusão de ambiente
    .height = Altura
    .normal = Normal

## Painel de propriedades do pincel

brush =
    .color = Cor
    .save-as-label = Salvar como
    .new-preset-name = Nome da nova predefinição
    .import-abr = Importar .abr…
    .abr-filter = Pincéis do Photoshop
    .no-preset = Nenhuma predefinição selecionada
    .cavity = Máscara de cavidade
    .cavity-enable = Pintar pela curvatura
    .cavity-cavities = Cavidades
    .cavity-ridges = Arestas
    .cavity-threshold = Limiar
    .cavity-width = Suavidade
    .cavity-invert = Inverter
    .cavity-no-map = Faça o bake do mapa de Curvatura para usar isto (painel Bakes).
    .stamped = Carimbo bitmap
    .stamp-angle = Ângulo do carimbo
    .angle-none = Sem rotação
    .angle-fixed = Fixo
    .angle-follow = Seguir o traço
    .angle-random = Aleatório
    .angle-degrees = Ângulo
    .angle-offset = Deslocamento
    .jitter-size = Variação de tamanho
    .jitter-angle = Variação de ângulo
    .jitter-position = Dispersão
    .jitter-flow = Variação de fluxo
    .stamp-image = Imagem do carimbo
    .stamp-none = Nenhuma (um quadrado cheio)
    .size = Tamanho
    .method = Método do traço
    .method-space = Espaçado
    .method-airbrush = Aerógrafo
    .method-dash = Tracejado
    .method-drag-dot = Ponto arrastado
    .method-rate = Taxa
    .method-dash-ratio = Proporção do traço
    .method-dash-length = Comprimento do traço
    .preset = Predefinição
    .preset-none = Nenhuma
    .broken = { $count ->
        [one] { $count } com defeito
       *[other] { $count } com defeito
    }
    .overridden = { $count ->
        [one] { $count } substituída
       *[other] { $count } substituídas
    }
    .name = Nome
    .color = Cor
    .alpha = Opacidade
    .hardness = Dureza
    .pressure-gamma = Gama da pressão
    .pressure-curve = Curva de pressão
    .pressure-flow = Pressão → fluxo
    .pressure-size = Pressão → tamanho
    .stabilizer = Estabilizador (one-euro)
    .min-cutoff = Corte mínimo
    .beta = Beta
    .d-cutoff = Corte d
    .lazy-mouse = Lazy mouse
    .radius-px = Raio (px)
    .strength = Intensidade
    .spacing = Espaçamento
    .dabs-per-radius = Dabs por raio
    .pressure-alpha = Pressão → opacidade
    .pressure-radius = Pressão → raio
    .curve-presets = Predefinições
    .curve-preset-linear = Linear
    .curve-preset-smooth = Suave
    .curve-preset-ease = Acelerada
    .wash-mode = Modo
    .wash = Lavar
    .build-up = Construir
    .falloff = Atenuação
    .falloff-smooth = Suave
    .falloff-smoother = Mais suave
    .falloff-sphere = Esfera
    .falloff-root = Raiz
    .falloff-sharp = Acentuada
    .falloff-sharper = Mais acentuada
    .falloff-linear = Linear
    .falloff-inverse-square = Quadrado inverso
    .falloff-constant = Constante
    .falloff-custom = Personalizada
    .front-face-falloff = Atenuação de faces oblíquas
    .save-as-label = Salvar como
    .save-as-hint = Nome da nova predefinição
    .save-failed = Falha ao salvar: { $error }
    .save-as-needs-name = Salvar como precisa de um nome
    .save-as-needs-preset = Salvar como precisa de uma predefinição ativa
    .save-as-no-dir = Falha em Salvar como: sem pasta de predefinições do usuário
    .save-as-failed = Falha em Salvar como: { $error }
    .reset-failed = Falha ao redefinir: { $error }
    .tool = Ferramenta
    .tool-paint = Pintar
    .tool-smudge = Borrar
    .tool-clone = Clonar
    .tool-eraser = Borracha
    .tool-pick = Conta-gotas
    .tool-id-mask = Máscara de ID
    .erase-channels = Canais da borracha
    .erase-hint = Por padrão apaga só o alfa; R/G/B apagam aquele canal de cor.
    .erase-hint-more = Só o alfa por padrão (os dados de cor são mantidos, então desfazer os restaura). Ativar R/G/B apaga aquele canal de cor até zero mantendo o alfa.
    .smudge-strength = Intensidade
    .smudge-smear = Espalhamento
    .clone-offset = Deslocamento da origem (UV)
    .clone-follow = Seguir o traço
    .clone-hint = Alt+clique na vista UV 2D para definir a origem.
    .symmetry = Simetria
    .symmetry-mirror = Espelhar
    .symmetry-axis = Eixo
    .symmetry-axis-x = U (X)
    .symmetry-axis-y = V (Y)
    .symmetry-offset = Deslocamento (UV)
    .symmetry-hint = Arraste a linha do espelho na vista UV 2D para movê-la.
    .symmetry-radial = Radial
    .symmetry-count = Cópias
    .symmetry-flip-u = Inverter U
    .symmetry-flip-v = Inverter V
    .line-constraint = Linha reta
    .line-constraint-off = Desligada
    .line-constraint-line = Linha
    .line-constraint-snap = Snap de ângulo
    .line-constraint-angle = Ângulo do snap
    .line-constraint-hint = Ancorada no início do traço; o snap de ângulo trava a direção.
    .line-constraint-hint-more = Ancorada no início do traço; o snap de ângulo trava a direção em múltiplos do ângulo.
    .projection = Projeção
    .projection-screen = 3D (pinte o que vê)
    .projection-uv = Somente UV
    .projection-hint = O 3D pinta a malha sob o ponteiro; somente UV deixa a vista 3D orbitar.
    .projection-hint-more = O 3D pinta através da malha sob o ponteiro (erros ignoram); somente UV orbita na viewport 3D.
    .quick-mask = Máscara rápida
    .quick-mask-mode = Modo máscara (X): os traços pintam a máscara
    .quick-mask-active = Restringir a pintura pela máscara
    .quick-mask-paint = Pintura da máscara
    .quick-mask-allow = Branco (permite)
    .quick-mask-block = Preto (bloqueia)
    .quick-mask-invert = Inverter (I)
    .quick-mask-clear = Limpar
    .quick-mask-fill-image = Preencher máscara a partir de imagem…
    .quick-mask-fill-images = Imagens
    .quick-mask-inverted = invertida
    .quick-mask-hint = O vermelho marca texels bloqueados. Salva com o projeto, sem desfazer.
    .quick-mask-hint-more = O vermelho marca os texels bloqueados. A máscara é salva com o projeto (planos de 8 bits no sidecar de pintura), mas não pode ser desfeita.

## Painel de camadas

layers =
    .duplicate = Duplicar camada
    .move-up = Mover camada para cima
    .move-down = Mover camada para baixo
    .set-header = Conjunto de texturas: { $set }
    .add-paint = + Camada de pintura
    .add-menu = + ▼
    .add-menu-hint = Adicionar camada de preenchimento, pasta ou material
    .masks-section = Máscaras
    .masks-empty = Adicione uma camada e depois uma máscara aqui.
    .mask-add = + Máscara
    .mask-default-name = Máscara para { $layer }
    .mask-remove = Remover máscara
    .mask-done = Concluir
    .mask-edit = Pintar máscara
    .geometry-section = Máscara de geometria
    .geometry-empty = Selecione uma camada para editar a máscara de geometria dela.
    .geometry-no-mesh = Carregue uma malha para listar as partes e os tiles dela.
    .geometry-meshes = Malhas
    .geometry-tiles = Tiles UV
    .geometry-tile = Tile { $tile }
    .geometry-include-all = Incluir tudo
    .geometry-exclude-all = Excluir tudo
    .geometry-invert = Inverter
    .geometry-copy = Copiar máscara
    .geometry-paste = Colar máscara
    .geometry-paste-empty = Nenhuma máscara de geometria na área de transferência.
    .default-paint-name = Pintura { $n }
    .default-fill-name = Preenchimento { $n }
    .kind-paint = pintura
    .kind-fill = preenchimento
    .kind-folder = pasta
    .kind-material = material
    .kind-vector = vetor
    .kind-instance = instância
    .instance-this = ⊗ Instância
    .instance-of = instância de { $source }
    .instance-name = { $source } (instância)
    .instance-paint-hint = Pinte a origem, não a instância.
    .attach-smart-mask-tip = Anexar esta máscara inteligente
    .delete-layer-tip = Excluir camada (pede confirmação)
    .add-smart-material-tip = Adicionar este material inteligente
    .smart-params-header = Parâmetros inteligentes
    .smart-params-missing = A predefinição inteligente { $name } não está mais na biblioteca.
    .add-material = + Adicionar camada de material
    .default-material-name = Material { $n }
    .flatten = Achatar seleção
    .flatten-needs-two = Selecione duas ou mais camadas para achatar.
    .material-channels = Canais do material
    .material-id = Material
    .material-id-none = (sem material)
    .material-no-defs = Sem materiais — salve um grafo como material primeiro.
    .material-reset-channels = Redefinir canais
    .material-refresh = Atualizar material
    .material-channel-opacity = Opacidade
    .material-badge-no-params = Sem material — escolha abaixo.
    .material-badge-missing-def = Definição { $id } ausente — escolha outra ou salve de novo.
    .material-ignored = Ignora canais não declarados: { $channels }
    .material-unpaintable = Publica via refresh — os traços não o pintam.
    .fill-unpaintable = Publica por procedimento — os traços não o pintam. Pinte a máscara.
    .folder-unpaintable = Não tem pixels — selecione uma camada de pintura.
    .base-paint = Pintura base
    .base-paint-hint = Pintura que não pertence a nenhuma camada: projetos v1 e traços feitos sem camada selecionada.
    .budget-blocked = Orçamento de planos estourado ({ $bytes } bytes)
    .vector-refused = Rasterização vetorial recusada: { $error }
    .budget-line = Memória de planos { $used } / { $cap } bytes
    .stroke-refused = Traço recusado
    .tombstone-lost = Camada { $layer } recriada vazia ao desfazer (pixels aposentados liberados)
    .dormant-badge = Resultado pré-v2 vive na pintura base

## Importação de mapas da malha

import =
    .title = Importar mapas da malha
    .hint = Solte ou escolha uma pasta de arquivos NomeDoConjunto_mapa.png.
    .hint-more = Solte uma pasta de arquivos NomeDoConjunto_mapa.png (o que o baker gera) ou escolha uma abaixo. Mapas conhecidos vão para os canais do conjunto de texturas; sufixos desconhecidos viram canais do usuário. Cada importação cria uma camada nova — nada é sobrescrito.
    .choose = Escolher pasta…
    .apply = Importar como camadas
    .need-project = Salve ou abra um projeto primeiro — as importações ficam guardadas no projeto, endereçadas por hash, antes de virar camadas.
    .no-files = Nenhum arquivo verificado ainda.
    .scan-failed = Falha ao ler a pasta: { $error }
    .scanned = { $matched } arquivo(s) encaminhado(s), { $unmatched } ignorado(s).
    .applied = { $count ->
        [one] { $count } arquivo importado como camada nova.
       *[other] { $count } arquivos importados como camadas novas.
    }
    .matched-title = { $count ->
        [one] { $count } arquivo encaminhado
       *[other] { $count } arquivos encaminhados
    }
    .unmatched-title = { $count ->
        [one] { $count } arquivo ignorado
       *[other] { $count } arquivos ignorados
    }
    .row-matched = { $file } → { $set } / { $channel } como “{ $layer }”
    .row-unmatched = { $file } — { $reason }
    .reason-not-png = não é um PNG (o baker gera PNG)
    .reason-no-separator = sem o separador “_” — não é um nome NomeDoConjunto_mapa
    .reason-empty-set = nada antes do “_” — sem nome de conjunto de texturas
    .reason-empty-suffix = nada depois do “_” — sem nome de mapa
    .reason-tile-suffixed = saída UDIM com sufixo de tile (Conjunto_mapa_tile) — importe os arquivos de cada tile separadamente
    .reason-unsafe-channel = o nome do mapa tem um caractere que uma pasta de canal não pode usar em todos os sistemas (: \ / * ? < > | " ou um caractere de controle)
    .size-mismatch = Tamanho incompatível — camada vazia
    .budget-refused = Orçamento estourado na importação ({ $bytes } bytes) — camada vazia
    .decode-failed = Arquivo ilegível — camada vazia

## Propriedades da camada de preenchimento

fill =
    .section = Camadas de preenchimento
    .none = Sem camadas de preenchimento — adicione uma pelo painel Camadas.
    .proj-uv = UV
    .proj-triplanar = Triplanar
    .proj-planar = Planar
    .proj-spherical = Esférica
    .proj-cylindrical = Cilíndrica
    .axis = Eixo
    .axis-x = X
    .axis-y = Y
    .axis-z = Z
    .sharpness = Nitidez
    .scale = Escala
    .src-solid = Cor sólida
    .src-gradient = Gradiente
    .src-noise = Ruído
    .src-graph = Snapshot do grafo
    .alpha = Alfa
    .color-a = Cor A
    .color-b = Cor B
    .angle = Ângulo
    .seed = Semente
    .octaves = Oitavas
    .graph-note = Apenas um snapshot: reavalie o grafo para atualizar (a ligação viva com o grafo é um follow-up).
    .poly-tool = Preenchimento por polígono
    .poly-armed = Capturar cliques (laço)
    .poly-hint = Durante a captura, os cliques na vista UV 2D constroem a máscara em vez de pintar.
    .poly-mode-polygon = Polígono (laço)
    .poly-mode-triangle = Triângulo
    .poly-mode-mesh = Ilha da malha
    .poly-mode-uv-chunk = Ilha UV
    .poly-points = Pontos do laço
    .poly-pick = Triângulo escolhido
    .poly-no-pick = nenhum
    .poly-undo-point = Desfazer ponto
    .poly-clear = Limpar
    .poly-apply = Aplicar máscara
    .poly-clear-mask = Remover máscara

## Painel de histórico

history =
    .section-controls = Desfazer / refazer
    .section-log = Registro da sessão
    .undo = ↺ Desfazer
    .redo = ↻ Refazer
    .split-redo = ⇥ Dividir refazer
    .split-done = { $count ->
        [one] Divisão: refez 1 traço da entrada mesclada
       *[other] Divisão: refez o primeiro de { $count } traços mesclados
    }
    .split-refused = Nada para dividir (o próximo refazer é um traço único ou o envelope está cheio).
    .journal = { $count ->
        [one] { $count } entrada no histórico
       *[other] { $count } entradas no histórico
    }
    .empty = Nenhum histórico ainda.
    .op-add-paint = Adicionar camada de pintura
    .op-add-fill = Adicionar camada de preenchimento
    .op-add-folder = Adicionar camada de pasta
    .op-add-material = Adicionar camada de material
    .op-add-instance = Adicionar camada de instância
    .op-add-vector = Adicionar camada de vetor
    .op-remove = Remover camada
    .op-reorder = Reordenar camada
    .op-set-opacity = Definir opacidade
    .op-set-visible = Definir visibilidade
    .op-set-blend = Definir modo de mesclagem
    .op-rename = Renomear camada
    .op-set-fill = Camada de preenchimento
    .op-set-vector = Editar caminho vetorial
    .op-set-material = Definir material
    .op-set-instance-source = Definir origem da instância
    .op-attach-mask = Anexar máscara
    .op-detach-mask = Remover máscara
    .op-set-mask-enabled = Alternar máscara
    .op-set-geometry-mask = Definir máscara de geometria
    .op-flatten = Achatar camadas
    .op-brush-stroke = Traço de pincel
    .op-graph-add-node = Adicionar nó
    .op-graph-remove-node = Remover nó
    .op-graph-connect = Conectar nós
    .op-graph-disconnect = Desconectar nós
    .op-graph-set-param = Definir parâmetro do nó
    .op-graph-set-output = Definir saída do grafo
    .op-graph-load = Carregar grafo
    .op-bake = Bake
    .op-export = Exportação
    .op-filter-apply = Aplicar filtro
    .op-quick-mask = Máscara rápida
    .strokes = Traços de borrar / clonar / borracha
    .undo-stroke = ↺ Desfazer traço
    .redo-stroke = ↻ Refazer traço
    .travel-note = Linhas de camada rebobinam camadas, linhas de traço rebobinam a pintura — cada uma por si.

## Seletor de tiles UDIM (Bakes + Exportação)

tiles =
    .none = nenhuma
    .label = Tiles:
    .tile = Tile { $tile }

## Combo de tamanho (Bakes + Exportação)

size =
    .vram-note = { $size } × { $size } (~{ $mib } MB/buffer de texels)

## Vista UV 2D
## PSD flatten-import (§7 row 101 — the composite-first honest flatten)

psd-import =
    .title = Importar PSD
    .hint = Solte um .psd para importar a imagem achatada como conjunto de texturas.
    .hint-more = Solte um arquivo .psd do Photoshop. A composição achatada importa como um conjunto de texturas na resolução nativa; sem composição, o rasterizador honesto aplica camadas de pixel, opacidade de grupo e máscaras 1:1, e todo desvio entra no relatório de importação.
    .no-files = Nenhum PSD escaneado ainda.
    .scanned = { $matched } arquivo(s) PSD roteado(s), { $unmatched } ignorado(s).
    .apply = Importar PSD
    .report-title = Relatório de importação
    .row-matched = { $file } → conjunto “{ $set }”
    .row-unmatched = { $file } — { $reason }
    .reason-not-psd = não é um arquivo .psd

## .spp import (ruling 1 — import-only forever; the report is the artifact)

spp-import =
    .extract-channels = Extrair { $count } canal(is) como camadas
    .title = Importar .spp do Substance
    .hint = Solte um projeto .spp do Substance 3D Painter para importar seus canais.
    .hint-more = Solte um projeto .spp do Adobe Substance 3D Painter. O leitor importa os canais que consegue analisar com honestidade e relata cada conjunto de dados — grafos HBO são listados por era, não importados; a geometria continua FBX/USD.
    .no-files = Nenhum arquivo .spp escaneado ainda.
    .apply = Importar .spp
    .row-pending = { $file } aguardando
    .report-title = { $file } — Substance { $version }
    .set-row = Conjunto “{ $set }” — { $count } canal(is)
    .channel-row = { $channel } ({ $w}×{ $h}, { $c} componente(s))
    .note-row = { $note }


uv =
    .no-mesh = nenhuma malha carregada
    .mask-mode = MODO MÁSCARA (X para sair)
    .isolate = Canal
    .all-channels = Todos os canais
    .pick-applied = Amostrada { $color } para a camada de preenchimento
    .pick-applied-count = { $count } canais amostrados para novas camadas de preenchimento
    .pick-failed = Falha ao amostrar material: não foi possível ler { $channel }
    .vector-edit-hint = Vetor: clique adiciona · direito apaga · C fecha · Shift/Alt alças recolhidas

## Ferramentas de caminho de pintura (§2 P1)

path =
    .tool = Caminho de pintura
    .armed = Editar caminho (captura cliques)
    .hint = Durante a edição, os cliques na vista UV 2D constroem o caminho.
    .hint-more = Durante a edição, os cliques na vista UV 2D constroem o caminho em vez de pintar. Arraste pontos para movê-los, clique num segmento para inserir, clique com o botão direito para excluir.
    .op-paint = Pintar
    .op-erase = Borracha
    .op-smudge = Borrar
    .closed = Laço fechado
    .points = Pontos
    .selected = Selecionado
    .size = Tamanho
    .opacity = Opacidade
    .replay = Repetir caminho
    .fill = Preencher caminho fechado
    .clear = Limpar caminho
    .no-paint = Sem sessão de pintura — repetir precisa do alvo da GPU.
    .need-points = Adicione ao menos dois pontos para repetir.

## Propriedades da camada vetorial (K4)

vector =
    .section = Vetor
    .none = Nenhuma camada vetorial.
    .closed = Caminho fechado
    .fill-rule = Regra de preenchimento
    .fill-rule-nonzero = Não zero
    .fill-rule-evenodd = Par-ímpar
    .fill = Preenchimento
    .stroke = Contorno
    .stroke-width = Largura do contorno
    .stroke-color = Cor do contorno
    .stroke-cap = Ponta do contorno
    .stroke-cap-butt = Reta
    .stroke-cap-round = Redonda
    .stroke-cap-square = Quadrada
    .stroke-join = Junção do contorno
    .stroke-join-miter = Miter
    .stroke-join-round = Redonda
    .stroke-join-bevel = Chanfro
    .stroke-miter-limit = Limite de miter
    .stroke-dash = Padrão de tracejado
    .stroke-dash-solid = Linha contínua
    .stroke-dash-offset = Deslocamento do tracejado
    .export-svg = Exportar SVG
    .export-saved = Exportado { $path }
    .export-failed = Falha ao exportar SVG: { $error }
    .import-svg = Importar SVG
    .imported = Importado como camada vetorial { $id }
    .imported-many = { $count } camadas vetoriais importadas
    .import-failed = Falha ao importar SVG: { $error }
    .imported-default = Caminho importado

## Saída de superfície HDR (§5, linha P1 85)

display-hdr =
    .title = HDR
    .toggle = Saída HDR
    .reason-not-exposed = Ainda não disponível: a camada de janelas desta versão (eframe) não expõe o espaço de cor da superfície, então o umber não pode perguntar ao display se ele suporta HDR.
    .reason-sdr-only = Este adaptador ou superfície só ofereceu o espaço de cor SDR.

## Por que uma ação está indisponível (a verificação única do registro, plano G0)

action =
    .unavailable-nothing-to-undo = Nada para desfazer
    .unavailable-nothing-to-redo = Nada para refazer
    .unavailable-no-mesh = Carregue uma malha primeiro
    .unavailable-not-editing-mask = Só ao editar a máscara rápida (X)
    .unavailable-bake-running = Um bake já está em andamento

## Dicas de mouse/teclado da barra de status (plano G1 g1-status-hints)

hint =
    .drop = Solte
    .straight-line = linha reta a partir do último traço
    .ctrl-shift = +Ctrl
    .snap-angle = ajustar a 5°
    .rmb-drag = Arrastar Dir
    .resize = tamanho / dureza
    .brackets = [ ]
    .size = tamanho do pincel
    .hud-size = Tamanho
    .hud-hardness = Dureza
    .hud-flow = Fluxo
    .hud-angle = Ângulo
    .alt-lmb = Alt+Esq
    .alt-mmb = Alt+Meio
    .alt-rmb = Alt+Dir
    .mmb = Meio
    .shift-mmb = Shift+Meio
    .load-mesh = uma malha para começar
    .ctrl-lmb = Ctrl+Esq
    .lmb-drag = Arrastar Esq
    .lmb = Esq
    .shift-lmb = Shift+Esq
    .wheel = Roda
    .ctrl-z = Ctrl+Z
    .paint = pintar
    .paint-stroke = pintar o traço
    .orbit = orbitar
    .pan = mover a vista
    .zoom = zoom
    .undo = desfazer
    .sample-color = amostrar a cor
    .select-region = selecionar a região
    .ctrl-alt-lmb = Ctrl+Alt+Esq
    .material-pick = amostrar material para a camada de preenchimento

## Avisos toast (integração G0)

notice =
    .mesh-load-failed = Falha ao carregar a malha
    .mask-fill-failed = Falha ao preencher a máscara
    .mesh-upload-failed = Falha ao enviar a malha
    .environment-failed = Falha ao carregar o ambiente
    .filter-failed = Falha ao aplicar o filtro
    .export-failed = Falha na exportação
    .save-failed = Falha ao salvar o projeto
    .open-failed = Falha ao abrir o projeto

## Pixel autosave recovery (C2-3)

recovery =
    .title = Recuperar trabalho não salvo?
    .body = O Umber fechou sem salvar da última vez. Há uma cópia salva automaticamente desse trabalho (camadas e pintura).
    .recover = Recuperar

## Paleta de comandos (plano G3)

palette =
    .placeholder = Digite um comando…
    .path-mask = Máscara rápida
    .path-tools = Ferramentas
    .path-brush = Pincel
    .brush-smaller = Pincel menor
    .brush-larger = Pincel maior

## Preferências (plano G3)

prefs =
    .title = Preferências
    .search = Buscar configurações…
    .section-interface = Interface
    .ui-scale = Escala da interface
    .ui-scale-auto = Escala da interface: automática (seguir o sistema)
    .splitter-hit-zone = Zona de ajuste maior dos divisores (mesa digitalizadora)
    .tooltips = Mostrar dicas
    .reduce-motion = Reduzir movimento
    .key-hints = Dicas de teclas na barra de status
    .show-fps = Taxa de quadros na barra de status
    .theme = Tema
    .accent = Acento
    .brush-shelf = Prateleira de pincéis sob a vista 3D
    .section-navigation = Navegação
    .nav-preset = Navegação com o mouse
    .nav-painter = Painter (Alt + mouse)
    .nav-umber = Umber clássico
    .nav-blender = Blender (botão do meio)
    .nav-wheel-invert = Inverter zoom da roda (cima = afastar)
    .nav-zoom-axis = Eixo do zoom por arraste
    .nav-zoom-both = Ambos os eixos
    .nav-zoom-vertical = Vertical
    .nav-zoom-horizontal = Horizontal
    .nav-env-override = UMBER_NAV está definido: ele substitui esta escolha nesta execução.
    .section-keymap = Atalhos de teclado
    .keymap-preset = Predefinição
    .keymap-preset-umber = Umber (padrão)
    .keymap-preset-blender = Estilo Blender
    .keymap-preset-custom = Personalizado
    .keymap-search = Buscar ações ou teclas (ex.: ctrl s)…
    .keymap-col-action = Ação
    .keymap-col-binding = Atalho
    .keymap-col-alt = Alternativo
    .keymap-unbound = —
    .keymap-press-keys = Pressione as teclas…
    .keymap-button-tip = Clique e pressione o novo atalho. Esc cancela; Backspace limpa (ou restaura o padrão).
    .keymap-conflict = Conflita com { $action }: não atribuído.
    .keymap-copy = Copiar atalhos alterados
    .keymap-paste = Colar atalhos
    .keymap-paste-hint = keymap=…
    .keymap-paste-invalid = Não é uma linha de atalhos: nada mudou.
    .keymap-paste-conflict = { $key } seria { $first } e { $second } ao mesmo tempo: nada mudou.

## Dicas ricas (plano G3): só descrições, o registro imprime a tecla

tip =
    .hide-ui = Oculta os painéis, a barra de ferramentas e a barra de status: o viewport ocupa a janela. Tab de novo (ou o botão Mostrar interface) os traz de volta.
    .maximize = A área em foco ocupa a janela, mantendo o menu, a barra de ferramentas e a barra de status.
    .open-project = Abrir um projeto .umber salvo.
    .save-project = Salvar o projeto.
    .undo = Desfazer a última edição de camada.
    .redo = Refazer a última edição de camada desfeita.
    .wireframe = Mostrar o wireframe da malha sobre a pintura.
    .grid = Mostrar a grade do chão.
    .view-cycle-title = Modo de sombreamento
    .view-cycle = Alternar entre sombreamento iluminado e sem luz.
    .mask = Entrar ou sair do modo de máscara rápida: os traços pintam a máscara em vez da camada.
    .invert-mask = Inverter a máscara rápida.
    .palette-title = Paleta de comandos
    .palette = Encontrar e executar qualquer comando pelo nome.
    .brush-popup = Escolha um pincel pela amostra, no cursor.

## Espaços de trabalho (plano de GUI g5-workspaces)

workspace =
    .paint = Pintura
    .bake = Bake
    .export = Exportação
    .graph = Grafo
    .next = Próximo espaço de trabalho
    .prev = Espaço de trabalho anterior

## Teclas do modo de exibição (plano de GUI g6-display-mode-keys)

viewkeys =
    .material = Ver material
    .next-channel = Próximo canal
    .prev-channel = Canal anterior
    .next-map = Próximo mapa da malha
    .prev-map = Mapa da malha anterior
    .preset-both = Predefinição de viewport: 3D + 2D
    .preset-3d = Predefinição de viewport: só 3D
    .preset-2d = Predefinição de viewport: só 2D (UV)
    .preset-swap = Trocar as visualizações 3D e 2D
    .toast-material = Vendo o material
    .toast-unlit = Vendo sem iluminação
    .toast-channel = Canal:
    .toast-map = Mapa da malha:

## Menu de propriedade (plano de GUI g4-property-context-menu)

propmenu =
    .reset = Restaurar o padrão
    .copy = Copiar valor
    .paste = Colar valor
    .set-default = Definir como padrão
    .assign-shortcut = Atribuir Atalho
    .capture-hint = Pressione uma tecla para { $label } — Esc cancela, Backspace limpa
    .bound = { $label } vinculado a { $key }
    .unbound = { $label } sem atalho
    .capture-cancelled = Captura de atalho cancelada

## Faixa de contexto sobre o viewport (plano de GUI g6-contextual-toolbar)

strip =
    .size = Tamanho
    .flow = Fluxo
    .spacing = Espaçamento
    .lazy = Lazy mouse (D)
    .symmetry = Simetria (L)
    .no-paint = sem sessão de pintura
    .no-preset = nenhum preset selecionado

# O botão Overlays do viewport + popover (plano de GUI g6-overlays-popover).
overlays =
    .filter-raster = PNG / SVG
    .button = Overlays
    .tooltip = Overlays do viewport: wireframe, grade, costuras UV, orientação das faces, nome do canal.
    .wireframe = Wireframe
    .wireframe-opacity = Opacidade
    .grid = Grade do chão
    .uv-seams = Costuras UV
    .face-orientation = Orientação das faces
    .face-orientation-pending = A cor das faces traseiras depende da atualização do renderizador (ainda não desenhada).
    .channel-readout = Nome do canal no viewport
    .stencil = Estêncil
    .stencil-enable = Pintar através do estêncil
    .stencil-opacity = Opacidade do estêncil
    .stencil-reset = Redefinir estêncil
    .stencil-load = Carregar…
    .stencil-no-image = Nenhuma imagem de estêncil
    .stencil-load-failed = Estêncil não carregado: { $reason }
    .stencil-unreadable = não foi possível ler o arquivo.
    .stencil-too-large = { $width }×{ $height } passa do limite de { $max } pixels.
    .stencil-unsupported = não é um PNG (RGB ou RGBA de 8 bits) nem um SVG suportado.
    .stencil-unsupported-svg = não foi possível usar o SVG: { $detail }
    .stencil-n-hint = N alterna o estêncil — a tinta passa livre enquanto ele é ignorado.
    .stencil-gate-live = Máscara ativa ({ $width }×{ $height }, { $open }% aberta) — a tinta passa apenas onde ela abre.
    .projection = Projeção
    .projection-no-image = sem imagem
    .projection-load = Carregar…
    .projection-load-failed = falha ao carregar a projeção: { $reason }
    .projection-arm = Armar (congelar visão)
    .projection-apply = Aplicar na pintura
    .projection-opacity = Opacidade
    .projection-tile = Repetir
    .projection-tile-hint = Repete a imagem por toda a visão congelada em vez de deixar o lado de fora transparente. A sobreposição mostra só uma cópia.
    .projection-follow = Seguir câmera
    .projection-follow-hint = Aplicar projeta pela câmera e visão atuais em vez da visão congelada ao Armar.
    .projection-cull-backfaces = Ocultar faces traseiras
    .projection-cull-backfaces-hint = Superfícies voltadas para longe da câmera não recebem o decalque. Desmarque para pintar os dois lados.
    .projection-occlusion = Oclusão
    .projection-occlusion-hint = Texels atrás de uma superfície mais próxima não recebem o decalque. Desmarque para deixar cada texel coberto escrever.
    .displacement = Prévia de deslocamento
    .displacement-strength = Intensidade
    .displacement-hint = Desloca vértices por altura assada nas normais. Precisa textura de altura.

## Rótulos compartilhados da linha do seletor de cores (picker-app-sites;
## letras de canal são a convenção internacional — uma localização pode traduzi-las)
picker =
    .r = R
    .g = G
    .b = B
    .h = H
    .s = S
    .v = V

## The Assets panel's library browser (R-C1)

assets =
    .catalog-all = Todos
    .catalog-basic = Básicos
    .catalog-detail = Detalhe
    .catalog-texture = Textura
    .catalog-erase = Apagar
    .catalog-utility = Utilitários
    .catalog-other = Outros
    .refresh = Atualizar a lista
    .search = Buscar
    .brushes = Pincéis
    .materials = Materiais inteligentes
    .env-maps = Mapas de ambiente
    .filters = Filtros
    .meshes = Malhas
    .filter-apply-tip = Aplica este filtro à camada ativa (uma etapa de desfazer)
    .empty = Nada aqui ainda.
    .no-matches = Nenhum resultado para esta busca.
    .saved-searches = Buscas salvas
    .save-current = Salvar atual
    .save-current-tip = Salva a busca atual com o nome digitado (a própria busca quando nenhum nome é digitado)
    .saved-name-hint = Nome da busca salva
    .saved-apply-tip = Aplicar esta busca salva
    .saved-delete-tip = Excluir esta busca salva
    .import = Importar…
    .import-title = Importar
    .extra-dirs = Pastas de biblioteca extras
    .add-dir-tip = Adicionar esta pasta à biblioteca
    .remove-dir-tip = Remover esta pasta da biblioteca
    .use-brush-tip = Usar este pincel
    .add-material-tip = Adicionar este material à camada
    .attach-mask-tip = Anexar esta máscara à camada
    .drag-to-layers = Arraste para o painel de Camadas: materiais viram uma nova camada, máscaras se ligam à camada sob o drop. Solte fora de qualquer painel para arrastar uma cópia para o disco.
    .drag-out-saved = Cópia arrastada para fora salva em { $path }.
    .drag-out-failed = Falha ao arrastar para fora

# Command labels (queue row 154, wave 2b-i) — cmd.<dotted id with dashes>
cmd-file-new-project = Novo projeto
cmd-file-open-mesh = Abrir malha…
cmd-file-open-project = Abrir projeto…
cmd-file-save-project = Salvar
cmd-file-save-project-as = Salvar como…
cmd-edit-undo = Desfazer
cmd-edit-redo = Refazer
cmd-edit-split-redo = Dividir refazer
cmd-view-toggle-wireframe = Alternar aramado
cmd-view-toggle-grid = Alternar grade
cmd-view-cycle-view-mode = Alternar modo de visão
cmd-view-view-material = Ver material
cmd-view-next-channel = Próximo canal
cmd-view-prev-channel = Canal anterior
cmd-view-next-mesh-map = Próximo mapa de malha
cmd-view-prev-mesh-map = Mapa de malha anterior
cmd-view-viewport-preset-both = Predefinição de viewport: ambos
cmd-view-viewport-preset-3d = Predefinição de viewport: 3D
cmd-view-viewport-preset-2d = Predefinição de viewport: 2D
cmd-view-viewport-preset-swap = Trocar predefinições de viewport
cmd-paint-toggle-mask-mode = Alternar máscara rápida
cmd-paint-invert-mask = Inverter máscara
cmd-tool-brush-smaller = Pincel menor
cmd-tool-brush-larger = Pincel maior
cmd-tool-brush-popup = Seletor de pincéis
cmd-tool-select = Selecionar ferramenta
cmd-window-toggle-hide-ui = Alternar ocultar interface
cmd-window-toggle-maximize = Alternar maximizar
cmd-window-command-palette = Paleta de comandos
cmd-window-preferences = Preferências
cmd-window-next-workspace = Próximo espaço de trabalho
cmd-window-prev-workspace = Espaço de trabalho anterior
cmd-layer-add-paint = Adicionar camada de pintura
cmd-layer-add-fill = Adicionar camada de preenchimento
cmd-layer-add-folder = Adicionar pasta de camadas
cmd-window-show-layers = Mostrar painel Camadas
cmd-window-show-texture-sets = Mostrar painel Conjuntos de texturas
cmd-window-show-assets = Mostrar painel Assets
cmd-window-show-bakes = Mostrar painel Bakes
cmd-window-show-export = Mostrar painel Exportação
cmd-window-show-history = Mostrar painel Histórico
cmd-bake-run = Fazer bake (configuração atual)
cmd-export-run = Exportar (configuração atual)
cmd-window-fold-left = Recolher coluna esquerda
cmd-window-fold-right = Recolher coluna direita
rail-expand = Expandir a coluna

## The panel-group menu under each tab bar's end button (UI/UX U2-3).
dock =
    .group-closed = Painéis fechados

## Modos de mesclagem (auditoria F10 — nunca o nome Debug)

blend =
    .normal = Normal
    .passthrough = Passagem (pasta)
    .multiply = Multiplicar
    .screen = Tela
    .overlay = Sobrepor
    .darken = Escurecer
    .lighten = Clarear
    .add = Adicionar (Dodge linear)
    .subtract = Subtrair
    .difference = Diferença
    .soft-light = Luz suave
    .hard-light = Luz dura
    .color-dodge = Dodge de cor
    .color-burn = Burn de cor
    .linear-burn = Burn linear
    .divide = Dividir
    .inverse-divide = Divisão inversa
    .inverse-subtract = Subtração inversa
    .exclusion = Exclusão
    .add-sub = Adicionar/Subtrair
    .vivid-light = Luz vívida
    .linear-light = Luz linear
    .pin-light = Luz de pino
    .disable = Desativado
    .replace = Substituir
    .tint = Matiz
    .saturation = Saturação
    .color = Cor
    .value = Valor
    .normal-combine = Normal (Combinar)
    .normal-detail = Normal (Detalhe)
    .normal-inverse-detail = Normal (Detalhe inverso)
