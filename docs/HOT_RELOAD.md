# Hot reload pour le développement (étude du 30/11/2026)

## Verdict

`subsecond` (Dioxus 0.7, `dx serve --hotpatch`) ne marche pas avec Phoenix sans tout réorganiser.

- Subsecond ne patche que la crate « tip », celle qui contient `main.rs`. Les modifications des autres crates du workspace sont ignorées, et la doc dit qu'un `main.rs` qui importe un `lib.rs` ne se patche pas correctement. Le support du workspace est prévu, mais il est absent de la 0.7.10 comme de la 0.8.0-alpha.
- Chez nous, `crates/phoenix-app/src/main.rs` fait 51 lignes. Les ~94 000 lignes d'interface sont dans la lib `phoenix_app`, qui sert aussi aux examples (`real_shots`, etc.) et aux tests. Un hot-patch ne toucherait donc aucun code d'interface.
- Il faudrait aussi `dx` (dioxus-cli), qui ajoute un gros build et ~1 à 2 Go sur `/home` (alors à 90 %). Les thread-locals sont remis à zéro à chaque patch, ce qui casserait le runtime GPUI.
- Côté GPUI, ce serait possible : il n'y a qu'une racine `impl Render for PhoenixApp` (`app.rs`), donc un seul `subsecond::call` suffirait. C'est l'organisation des crates qui bloque.

Pour ces raisons, aucun build expérimental de subsecond n'a été lancé. La feature `hot-reload` sert à la place au thème rechargé à chaud (option 1, ci-dessous).

## Chiffres actuels (logs de l'intégrateur, `~/.local/share/phoenix-queue/logs/batch-*.log`)

| Étape | Durée |
|---|---|
| Recompilation incrémentale de `phoenix-app` (dev) | 17 à 45 s, souvent environ 30 s |
| Lot avec plusieurs crates | 1 à 4 min |
| Lot de tests (`test`) | jusqu'à 7 min 14 s |

Aucun linker rapide n'est configuré (pas de mold ni de lld dans `.cargo/config.toml`, et aucun des deux n'est installé). L'édition de liens d'un binaire GPUI de cette taille prend une bonne part de ces ~30 s.

## Thème et tailles rechargés à chaud (feature `hot-reload`, en place)

Build de dev seulement : `cargo run -p phoenix-app --features hot-reload`. Sans la feature (release, bench, intégrateur), `theme::hot` se réduit à des fonctions vides inlinées : aucune dépendance en plus, aucun coût.

Phoenix lit `hot-theme.json` dans son dossier de configuration (ou le chemin donné par `PHX_HOT_THEME`), le surveille via inotify (crate `notify`) et redessine toutes les fenêtres à chaque écriture. Le fichier peut ne pas exister : il est pris en compte dès sa création. Un fichier invalide est ignoré (avertissement dans le log) et les dernières valeurs restent actives.

```json
{
  "colors": { "--background-base-lower": "#1a1a1e", "text-default": "#efeff1cc" },
  "sizes": { "space.md": 18, "member-list-w": 250, "server-bar-w": 72 }
}
```

- `colors` : n'importe quel token de `theme/generated.rs` (`NAMES`), avec ou sans `--`, en `#rrggbb` ou `#rrggbbaa`. La valeur passe avant le thème de profil et le thème client.
- `sizes` : `space.xxs` à `space.xxl` (échelle de densité), `member-list-w`, `server-bar-w`. Pour régler une autre valeur, remplace-la une fois par `theme::hot::size("ma-cle", 8.)` : après ce seul build, `"ma-cle"` se règle en direct. Reporte ensuite la valeur trouvée dans le code (avec sa source CSS) et retire l'appel.
- L'intégrateur lance en plus `cargo clippy -p phoenix-app --features hot-reload --lib` quand un lot touche `theme/hot.rs` ou `crates/phoenix-app/Cargo.toml`.

## mold sur la machine de l'intégrateur (en place)

mold 3.0.0 (binaire officiel, somme SHA-256 vérifiée) est dans `~/.local/opt/mold`. `phoenix-integrate` exporte `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=~/.local/bin/phoenix-cc-mold` (`cc -B…/libexec/mold`). Le dépôt n'est pas modifié : les contributeurs gardent leur linker, et les builds release et bench (autres scripts, autre target) ne changent pas.

## Ce qui marcherait, du plus rentable au moins rentable

1. **(Fait, voir plus haut.) Thème et dimensions en données rechargées à chaud.** On met les couleurs, tailles et espacements dans un fichier (RON ou JSON) que l'app relit en dev quand il change (avec `notify`, derrière une feature `hot-reload` désactivée en release), puis on appelle `cx.refresh_windows()`. Ça donne 0 s de build et un changement visible en moins de 100 ms pour tout ce qui est réglage visuel, soit l'essentiel du travail de parité 1:1. Limite : la logique et la structure des vues demandent toujours un build.
2. **Relance automatique qui garde la session et la route.** On sauvegarde la route courante (serveur, salon, panneau ouvert, défilement) à la fermeture et on la restaure au démarrage avec `PHX_RESTORE_ROUTE=1`, plus un `cargo watch` qui relance l'app. Le coût est celui du build incrémental (~30 s), mais on retombe tout de suite sur la bonne vue. La session tient déjà via le keyring.
3. **(Fait, voir plus haut.) mold** (`-C link-arg=-fuse-ld=mold`, profil dev seulement). Il fait gagner une partie de l'édition de liens à chaque build, pour les agents comme pour l'intégrateur. Il faut l'installer (paquet `mold`) et l'intégrateur doit le valider. Le plan est déjà approuvé (mémoire « accélérer les builds »).
4. **dylib de l'UI rechargée** (`dlopen` d'une crate `cdylib`). On l'écarte : Rust n'a pas d'ABI stable, GPUI garde des types et des statics partagés entre l'hôte et la dylib (entités, `TypeId`, allocateur), et on risque des crashes difficiles à diagnostiquer. Le gain par rapport à 2 et 3 ne justifie pas ce risque.

## Pour les agents

Les agents ne compilent pas eux-mêmes : ils passent par `phoenix-submit` et un `target/` partagé. Le hot-patch ne changerait donc rien à leur boucle. Les options 1 et 3 profitent à tout le monde. L'option 1 permet aussi à un agent de corriger une valeur de parité sans passer par la file d'intégration, à condition de reporter ensuite la valeur dans le fichier de thème committé.

## À revoir

Quand subsecond saura patcher les crates du workspace (suivre les releases de DioxusLabs/dioxus), il suffira d'envelopper `PhoenixApp::render` dans `subsecond::call` derrière la feature `hot-reload`.
