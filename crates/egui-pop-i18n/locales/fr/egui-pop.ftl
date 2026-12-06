# Le texte d’egui-pop et ce que déclarent ses plugins, en français.
# Traduction de ../en/egui-pop.ftl, sous les mêmes clés.

category-agents = Agents

category-clipboard = Presse-papiers

category-dialogs = Dialogues

category-edit = Édition

category-editor = Éditeur

category-file = Fichier

category-help = Aide

category-jobs = Tâches

category-library = Photothèque

category-links = Liens

category-navigation = Navigation

category-notifications = Notifications

category-terminal = Terminal

category-theme = Thème

category-values = Valeurs

category-views = Vues

category-view = Affichage

category-window = Fenêtre

clip-application-x-egui-pop-inspect-json =
    .title = un élément inspecté

command-admin-close =
    .title = Fermer les réglages

command-admin-focus =
    .title = Réglages : modifier un focus

command-admin-open =
    .description = Tous les réglages en pages entières : les familles et leurs sections en arbre sur le côté, une seule recherche.
    .title = Réglages

command-admin-popOut =
    .description = Déplace les réglages entre la fenêtre principale et une fenêtre à eux.
    .title = Réglages : détacher

command-admin-quick =
    .description = Les réglages souvent changés et ceux changés récemment, modifiés sans ouvrir les Réglages.
    .title = Réglages rapides

command-admin-reset =
    .title = Rétablir un réglage dans une portée de valeurs

command-admin-set =
    .title = Changer un réglage dans une portée de valeurs

command-admin-wizard-open =
    .title = Ouvrir un assistant

command-admin-wizard-set =
    .title = Changer les valeurs d’un assistant

command-admin-wizard-next =
    .title = Assistant : étape suivante

command-admin-wizard-back =
    .title = Assistant : étape précédente

command-admin-wizard-skip =
    .title = Assistant : passer cette étape

command-admin-wizard-go =
    .title = Assistant : aller à une étape

command-admin-wizard-finish =
    .title = Assistant : terminer

command-admin-wizard-cancel =
    .title = Assistant : annuler

command-about =
    .description = Le nom de l’application, sa version, sa licence, ses auteurs et ses liens, avec ses informations de version à copier.
    .title = À propos de { $application }

command-about-read =
    .description = Le nom de l’application, sa version, sa description, ses licences, ses auteurs et ses liens, les versions d’egui-pop et d’egui, la plateforme, le moteur de rendu et les informations de version en texte.
    .title = Lire les informations sur l’application

command-help-report =
    .description = Ouvre un nouveau ticket dans le navigateur, prérempli avec les informations de version, la plateforme, la page affichée et le dernier élément inspecté ; si le journal est enregistré, montre d'abord ce que le signalement joint.
    .title = Signaler un problème

command-help-report-send =
    .description = Copie le signalement affiché par Signaler un problème et ouvre le nouveau ticket dans le navigateur, pour l'y coller.
    .title = Copier le signalement et ouvrir le ticket

command-help-suggest =
    .description = Ouvre un nouveau ticket pour une idée dans le navigateur, prérempli avec la page affichée.
    .title = Proposer une idée

command-app-devtools =
    .description = Ouvre ou ferme le panneau des outils de développement (quand le réglage Outils de développement est activé).
    .title = Outils de développement

command-app-fullscreen =
    .description = Occupe tout l’écran ; le bord du haut ramène la sortie.
    .title = Plein écran

command-app-palette =
    .description = Chercher et lancer n’importe quelle commande.
    .title = Palette de commandes

command-app-quit =
    .description = Fermer l’application.
    .title = Quitter

command-app-settings =
    .description = Tous les réglages, avec recherche, et les raccourcis clavier.
    .title = Réglages

command-app-settings-page =
    .description = Ouvre la fenêtre des réglages sur une page personnalisée (son identifiant).
    .title = Page de réglages

command-app-settings-window =
    .description = Tous les réglages et les raccourcis clavier sur un seul formulaire où chercher : la fenêtre des réglages d’avant.
    .title = Fenêtre des réglages

command-app-window-close =
    .description = Ferme la fenêtre, comme son bouton de fermeture.
    .title = Fermer la fenêtre

command-app-window-maximize =
    .description = Agrandit la fenêtre, ou la restaure.
    .title = Agrandir

command-app-window-menu =
    .description = Ouvre le menu de la fenêtre (restaurer, réduire, agrandir, fermer).
    .title = Menu de la fenêtre

command-app-window-minimize =
    .description = Réduit la fenêtre.
    .title = Réduire

command-clipboard-copy =
    .description = Copie depuis une source (`source`), l’un de ses éléments (`element`), dans l’emplacement de la session (`slot`) ; `cut` supprime ce qui a été copié ; `dry_run` dit ce qui serait copié et laissé de côté.
    .title = Copier depuis une source

command-clipboard-offers =
    .description = Ce que contient un emplacement (`slot`) : son type, son titre, ses formats et sa révision ; avec `target`, chaque façon de l’y coller, avec son aperçu.
    .title = Ce que propose le presse-papiers

command-clipboard-paste =
    .description = Colle l’emplacement de la session (`slot`) dans une cible (`target`), l’un de ses éléments (`element`), dans un format (`format`), par une transformation (`transform`), seulement certaines parties (`parts`), vérifié contre `if_rev` ; `dry_run` dit le plan et les changements sans les faire.
    .title = Coller dans une cible

command-clipboard-read =
    .description = L’élément d’un emplacement (`slot`, celui de la session par défaut), contenu compris ; celui de l’utilisateur est refusé à un agent sauf si l’hôte le permet.
    .title = Lire le presse-papiers

command-clipboard-write =
    .description = Met un élément dans un emplacement (`slot`, celui de la session par défaut) : son format (`format`), ses données (`data`), un titre (`title`).
    .title = Écrire le presse-papiers

command-code-actions =
    .description = Demande au fournisseur d’assistance les actions et corrections rapides au curseur.
    .title = Actions sur le code

command-code-complete =
    .description = Demande au fournisseur d’assistance des complétions au curseur.
    .title = Proposer des complétions

command-code-definition =
    .description = Demande au fournisseur d’assistance où est défini le symbole sous le curseur, et y va.
    .title = Aller à la définition

command-code-fold =
    .description = Replie le bloc au curseur (ou à `line`, à partir de 0).
    .title = Replier

command-code-hover =
    .description = Demande au fournisseur d’assistance ce qu’est le symbole sous le curseur, comme le survol.
    .title = Afficher le survol

command-code-set-diagnostics =
    .description = Remplace les diagnostics d’un éditeur de code par l’étape `code.diagnostics`.
    .title = Définir les diagnostics

command-code-toggle-breakpoint =
    .description = Pose ou retire un point d’arrêt sur la ligne du curseur (ou `line`, à partir de 0).
    .title = Basculer le point d’arrêt

command-code-unfold =
    .description = Déplie le repli au curseur (ou à `line`, à partir de 0).
    .title = Déplier

command-code-unfold-all =
    .description = Déplie tous les replis.
    .title = Tout déplier

command-context-go =
    .description = Va à un chemin de lieux (`places` : chaque `frame` avec son `payload`).
    .title = Aller à un lieu

command-context-hold =
    .description = Retient des groupes de la pile (`groups`, vide : toute la pile ; `place` pour les lieux) avec une raison (`reason`) : les transitions qui les touchent sont refusées jusqu’à leur libération. Rend son jeton.
    .title = Retenir la pile de contextes

command-context-read =
    .description = Les lieux et les modes actifs, leur révision, les retenues et les cadres déclarés, et ce que montre la barre d’état (`status` : l’identifiant, le texte, le ton, le compte et la progression de chaque élément visible, s’il est occupé, ses comptes d’erreurs et d’avertissements, et sa carte de survol).
    .title = Lire la pile de contextes

command-context-release =
    .description = Libère une retenue de la pile de contextes (`token`).
    .title = Libérer une retenue

command-context-request =
    .description = Demande une transition au propriétaire (`request` : `op` enter, leave, jump, go, set_mode, push_mode, pop_mode, clear_mode ou back), vérifiée contre `if_rev`, appliquée sauf avec `dry_run`.
    .title = Demander une transition de contexte

command-context-set-mode =
    .description = Active un mode (`mode`), ou l’empile (`push` : true) ; avec `group` et sans mode, désactive le groupe.
    .title = Activer un mode

command-crash-dismiss =
    .description = Supprime un rapport de plantage (`path`).
    .title = Supprimer un rapport de plantage

command-crash-reveal =
    .description = Ouvre le fichier d’un rapport de plantage (`path`).
    .title = Afficher un rapport de plantage

command-deeplink-open =
    .description = Ouvre un lien du schéma propre à l’application (`url`) par l’étape `deeplink.open`.
    .title = Ouvrir un lien de l’application

command-devtools-inspect =
    .description = Entre dans le mode inspection ou en sort : cliquez sur un élément (ou atteignez-le avec Tab et les flèches, puis Entrée) pour voir ce qu’egui-pop en sait (quand le réglage Outils de développement est activé).
    .title = Inspecter un élément

command-dialogs-move =
    .description = Déplace le dialogue affiché avec les flèches ; Entrée garde la place, Échap le remet où il était.
    .title = Déplacer le dialogue

command-edit-copy =
    .description = Copier la sélection.
    .title = Copier

command-edit-cut =
    .description = Couper la sélection : copiée une fois sa suppression acceptée.
    .title = Couper

command-edit-paste =
    .description = Coller dans le format le plus riche que l’élément actif accepte.
    .title = Coller

command-edit-pasteSpecial =
    .description = Choisir le format, la transformation ou les parties à coller, chacun avec son aperçu.
    .title = Collage spécial

command-edit-redo =
    .description = Rétablir la dernière modification annulée.
    .title = Rétablir

command-edit-undo =
    .description = Annuler la dernière modification.
    .title = Annuler

command-editor-find =
    .description = Ouvre la barre de recherche ; avec `query` (et `case_sensitive`, `whole_word`, `regex`), cherche et sélectionne la première occurrence après le curseur.
    .title = Rechercher

command-editor-find-next =
    .description = Sélectionne l’occurrence suivante de la recherche.
    .title = Occurrence suivante

command-editor-find-previous =
    .description = Sélectionne l’occurrence précédente de la recherche.
    .title = Occurrence précédente

command-editor-goto-line =
    .description = Ouvre le champ « aller à la ligne » ; avec `line` (à partir de 1), y place le curseur.
    .title = Aller à la ligne

command-editor-read =
    .description = Le texte de l’éditeur (ou les lignes `from_line` à `to_line`, à partir de 0, fin exclue), avec sa version, sa sélection et son état.
    .title = Lire le texte

command-editor-redo =
    .description = Rétablit la dernière modification annulée de l’éditeur.
    .title = Rétablir dans l’éditeur

command-editor-replace =
    .description = Ouvre la barre de recherche avec le remplacement ; avec `query` et `replacement`, remplace l’occurrence au curseur (ou toutes avec `all`).
    .title = Remplacer

command-editor-save =
    .description = Enregistre le texte de l’éditeur par l’étape `edit.save`.
    .title = Enregistrer

command-editor-select =
    .description = Sélectionne de `anchor` à `head` (`{"{"}line, col{"}"}` à partir de 0 ; `head` seul y place le curseur).
    .title = Sélectionner

command-editor-undo =
    .description = Annule la dernière modification de l’éditeur (son propre historique, comme Ctrl+Z dans l’éditeur).
    .title = Annuler dans l’éditeur

command-editor-write =
    .description = Modifie le texte par `edit.change` : tout le `text` ; ou `text` entre `from` et `to` (`{"{"}line, col{"}"}` à partir de 0) ; ou une liste de `changes`. Une seule étape d’annulation.
    .title = Écrire le texte

command-file-select-all =
    .description = Sélectionne tous les fichiers affichés dans le sélecteur de fichiers intégré ouvert, pour en choisir plusieurs. Refusé, la raison s’affichant dans le sélecteur, quand aucun n’est affiché.
    .title = Sélectionner tous les fichiers

command-file-toggle-selection =
    .description = Sélectionne ou désélectionne l’entrée en surbrillance du sélecteur de fichiers intégré ouvert, pour choisir plusieurs fichiers ou un dossier. Un dossier parmi des fichiers n’est pas sélectionné : le sélecteur le dit.
    .title = Sélectionner ou désélectionner l’entrée

command-file-back =
    .description = Le sélecteur de fichiers intégré ouvert revient au dossier qu’il montrait avant ; rien s’il n’y en a pas.
    .title = Précédent

command-file-forward =
    .description = Le sélecteur de fichiers intégré ouvert repart vers le dossier d’où il est revenu ; rien s’il n’y en a pas.
    .title = Suivant

command-file-reload =
    .description = Relit le dossier du sélecteur de fichiers intégré ouvert.
    .title = Recharger le dossier

command-file-toggle-hidden =
    .description = Affiche ou masque les fichiers cachés du sélecteur de fichiers intégré ouvert.
    .title = Afficher ou masquer les fichiers cachés

command-file-toggle-preview =
    .description = Affiche ou masque le volet d’aperçu du sélecteur de fichiers intégré, gardé pour le suivant (le réglage `files.preview`).
    .title = Afficher ou masquer l’aperçu

command-file-view-mode1 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 1, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 1

command-file-view-mode2 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 2, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 2

command-file-view-mode3 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 3, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 3

command-file-view-mode4 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 4, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 4

command-file-view-mode5 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 5, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 5

command-file-view-mode6 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 6, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 6

command-file-view-mode7 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 7, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 7

command-file-view-mode8 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 8, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 8

command-file-view-mode9 =
    .description = Affiche les entrées du navigateur de fichiers qui a le clavier (d’abord le sélecteur de fichiers intégré ouvert) dans son mode numéro 9, dans l’ordre de son sélecteur de mode ; rien quand il a moins de modes.
    .title = Mode d’affichage 9

command-file-edit-path =
    .description = Met le dossier du sélecteur de fichiers intégré ouvert dans son champ, comme un chemin à modifier ; à l’enregistrement, le nom reste à sa fin. Un chemin déjà saisi reste tel quel.
    .title = Modifier le chemin du dossier

command-file-new-folder =
    .description = Un nouveau dossier dans le sélecteur de fichiers intégré ouvert, qui le montre ensuite : demande son nom, ou le crée aussitôt avec `name`. Refusé sur un système de fichiers qui ne peut pas en créer (celui de la version web, en mémoire), la raison s’affichant dans le sélecteur.
    .title = Nouveau dossier

command-file-replace =
    .description = La réponse à la question posée avant de remplacer un fichier : termine le choix `id` avec `path`.
    .title = Remplacer le fichier

command-file-preview =
    .description = Les métadonnées de l’aperçu d’un fichier ou d’un dossier (`path`), comme le sélecteur intégré les montre : s’il s’agit d’un dossier, sa taille et sa date de modification, le fournisseur, le genre d’aperçu, les dimensions, les pages, les comptes d’un dossier, les informations propres au fournisseur, ou pourquoi il n’y en a pas ; ni pixels ni texte.
    .title = Aperçu d’un fichier

command-files-reveal =
    .description = Montre un fichier (`path`) sélectionné dans le gestionnaire de fichiers ; la demande d’un agent est confirmée par l’utilisateur.
    .title = Afficher dans le dossier

command-history-drop-snapshot =
    .description = Supprime l’un des instantanés d’un historique (`scope` ; aucune : là où va Annuler maintenant ; `snapshot`, son id), refusé si sa révision n’est plus `if_rev` ; avec `dry_run`, vérifie seulement qu’il existe.
    .title = Supprimer un instantané

command-history-jump =
    .description = Amène un historique (`scope`) à l’une de ses étapes (`to`, son id ; 0 : le début) par annulations ou rétablissements, tout ou rien, refusé si sa révision n’est plus `if_rev` ; avec `dry_run`, dit seulement quelles étapes il parcourrait.
    .title = Sauter dans un historique

command-history-list =
    .description = Chaque historique (sa portée : id, titre, s’il est local ou durable, sa limite), s’il est actif dans la fenêtre, sa révision, sa tête et ses comptes, et où vont Annuler et Rétablir maintenant avec ce qu’ils feraient.
    .title = Lister les historiques

command-history-read =
    .description = Les étapes d’un historique (`scope` ; aucune : là où va Annuler maintenant) : `undo`, la plus ancienne d’abord, et `redo`, la suivante en dernier ; pour chaque étape son id, son libellé et son texte dans la langue de l’interface, son origine, son groupe, son lieu et son heure ; la révision et la tête de l’historique ; ses instantanés (`snapshots`), les étapes remplacées que son propriétaire garde (`replaced`, chacune avec l’étape qu’elle suivait, `after`) et ce que son propriétaire prend en charge (`features`).
    .title = Lire un historique

command-history-redo =
    .description = Rétablit la dernière étape annulée d’un historique (`scope` ; aucune : là où va Rétablir maintenant), refusé si sa révision n’est plus `if_rev` ; avec `dry_run`, dit seulement ce qu’il rétablirait.
    .title = Rétablir dans un historique

command-history-restore =
    .description = Ramène un historique (`scope` ; aucune : là où va Annuler maintenant) à l’un de ses instantanés (`snapshot`, son id) en une nouvelle étape qu’une annulation défait, refusé si sa révision n’est plus `if_rev` ; avec `dry_run`, dit seulement ce qu’il changerait.
    .title = Restaurer un instantané

command-history-snapshot =
    .description = Fige l’état actuel d’un historique (`scope` ; aucune : là où va Annuler maintenant) sous `name` (aucun : numéroté), refusé si sa révision n’est plus `if_rev` ou si son propriétaire n’a pas d’instantanés ; avec `dry_run`, dit seulement ce qu’il prendrait.
    .title = Prendre un instantané

command-history-undo =
    .description = Annule la dernière étape d’un historique (`scope` ; aucune : là où va Annuler maintenant), refusé si sa révision n’est plus `if_rev` ; avec `dry_run`, dit seulement ce qu’il annulerait.
    .title = Annuler dans un historique

command-history-undo-step =
    .description = Annule une étape d’un historique (`scope` ; aucune : là où va Annuler maintenant ; `step`, son id) hors de l’ordre : la plus récente comme le fait une annulation, une plus ancienne par une nouvelle étape qui remet ses valeurs, refusé quand une étape suivante a changé l’une d’elles ou quand son propriétaire ne le permet pas, et si sa révision n’est plus `if_rev` ; avec `dry_run`, vérifie seulement.
    .title = Annuler une étape

command-job-cancel =
    .description = Demande à l’hôte d’annuler la tâche `id` ; elle apparaît en cours d’annulation jusqu’à ce que l’hôte confirme.
    .title = Annuler une tâche

command-job-pause =
    .description = Demande à l’hôte de mettre en pause la tâche `id`.
    .title = Mettre une tâche en pause

command-job-resume =
    .description = Demande à l’hôte de reprendre la tâche `id` mise en pause.
    .title = Reprendre une tâche

command-job-retry =
    .description = Demande à l’hôte de relancer la tâche `id` échouée ou annulée.
    .title = Relancer une tâche

command-library-filter =
    .description = Règle le filtre d’une photothèque (`filter` : `text`, `min_rating`, `labels`, `flags`, `tags`, `from`, `to` ; `{"{"}{"}"}` l’efface), par l’étape `library.filter` de son champ de recherche.
    .title = Filtrer des images

command-library-flag =
    .description = Retient, rejette ou démarque des images (`flag` : pick, reject, none) : `keys`, sinon la sélection ; par `library.flag`.
    .title = Marquer des images

command-library-label =
    .description = Pose une étiquette de couleur (`label` : red, yellow, green, blue, purple) sur des images ou l’enlève (`on` ; sinon inversée d’après l’image du curseur) : `keys`, sinon la sélection ; par `library.label`.
    .title = Étiqueter des images

command-library-rate =
    .description = Note des images (`rating`, de 0 à 5) d’une photothèque : `keys`, sinon sa sélection ; par son étape `library.rate`.
    .title = Noter des images

command-library-select =
    .description = Sélectionne des images d’une photothèque par clé (`keys`, le curseur sur `cursor` ou la dernière clé), par son étape `library.select`.
    .title = Sélectionner des images

command-library-tag =
    .description = Ajoute des mots-clés (`add`) à des images et en enlève d’autres (`remove`) : `keys`, sinon la sélection ; par `library.tag`.
    .title = Indexer des images

command-links-check =
    .description = Ce qu’est un lien (`target`) et comment il s’ouvrirait (`how`, `source`) : son genre, la manière, si l’utilisateur serait consulté, le verdict de la règle et les capacités de l’ouvreur ; rien n’est ouvert et aucune étape ne s’exécute.
    .title = Vérifier un lien

command-links-confirmed =
    .description = La réponse de l’utilisateur à la confirmation d’un lien (`id`, `trust`).
    .title = Ouvrir le lien confirmé

command-links-copy =
    .description = Copie un lien (`target`) par le presse-papiers.
    .title = Copier un lien

command-links-open =
    .description = Ouvre un lien (`target`) à la manière de son genre ou selon `how` (auto, outside, inside, reveal) ; la demande d’un agent est toujours confirmée par l’utilisateur ; `dry_run` dit le genre, la manière, s’il demanderait et le verdict, sans rien ouvrir.
    .title = Ouvrir un lien

command-logs-reveal =
    .description = Ouvre le dossier des fichiers journaux de l’application.
    .title = Afficher le dossier des journaux

command-nav-back =
    .description = Dépile le dernier mode empilé, sinon quitte le lieu affiché pour son parent.
    .title = Retour

command-nav-enter =
    .description = Entre dans un lieu sous celui affiché (`frame`, `payload`).
    .title = Entrer dans un lieu

command-nav-up =
    .description = Quitte le lieu affiché pour son parent.
    .title = Remonter au lieu parent

command-notify-act =
    .description = Exécute une action d’une notification (`id`, `action`), comme un clic dessus.
    .title = Agir sur une notification

command-palettes-reset =
    .description = Remet les palettes flottantes là où elles s’ouvrent d’abord, déroulées et à la taille de leur contenu.
    .title = Réinitialiser les palettes

command-palettes-toggle =
    .description = Masque les palettes qui ne sont pas épinglées, ou les affiche de nouveau.
    .title = Masquer ou afficher les palettes

command-status-item-hide =
    .description = Masque un élément de la barre d’état (`id`) à l’endroit affiché, ou l’affiche de nouveau (`hidden` : false).
    .title = Masquer un élément de la barre d’état

command-status-item-hover =
    .description = Ouvre la carte de survol d’un élément de la barre d’état (`id` ; par défaut celui qui a le focus clavier), comme le survol. Échap la ferme.
    .title = Afficher la carte d’un élément de la barre d’état

command-status-item-move =
    .description = Déplace un élément de la barre d’état (`id`) d’un pas vers son début ou sa fin (`toward` : start ou end), à l’endroit affiché.
    .title = Déplacer un élément de la barre d’état

command-status-item-open =
    .description = Ouvre la fenêtre contextuelle d’un élément de la barre d’état (`id`), comme un clic dessus, ou la ferme (`open` : false).
    .title = Ouvrir un élément de la barre d’état

command-theme-generate =
    .description = Écrit une gamme générée à partir d’une couleur source (`seed`, #rrggbb) sur une gamme de couleurs du thème (`scale`) : nuances 1 à 12 et contrast, pour la variante éditée, claire ou sombre ; annulée en une fois.
    .title = Générer une gamme de couleurs

command-theme-export =
    .description = Le thème en cours d’édition comme fichier .tokens.json (`name`) : $extends sa base, les jetons modifiés avec leur type ; une paire claire et sombre en un seul fichier portant sa contrepartie.
    .title = Exporter le thème

command-theme-import =
    .description = Charge un fichier .tokens.json (`text`) dans l’éditeur de thème, par l’étape theme.load ; dit quels jetons ont été laissés de côté (`skipped`) et avec quels avertissements il a été lu (`warnings`).
    .title = Importer un thème

command-theme-read =
    .description = Le thème en cours d’édition : sa base, les jetons modifiés, l’historique et les paires de contraste en échec ; avec `path`, un seul jeton, sa valeur, son alias et ses mesures de contraste.
    .title = Lire le thème

command-theme-redo =
    .description = Rétablit la dernière modification annulée de l’éditeur de thème.
    .title = Rétablir une modification du thème

command-theme-set =
    .description = Donne une valeur à un jeton du thème en cours d’édition (`path`, `value` : une valeur DTCG brute ou l’alias d’un autre jeton, null pour celle du thème de base), par l’étape theme.token ; annulable.
    .title = Modifier un jeton du thème

command-theme-start =
    .description = Repart d’un thème (`base`) dans l’éditeur de thème, son historique vidé, par l’étape theme.load.
    .title = Partir d’un thème

command-theme-undo =
    .description = Annule la dernière modification de l’éditeur de thème, par l’étape theme.token.
    .title = Annuler une modification du thème

command-tips-browse =
    .description = Toutes les astuces, par plugin qui les déclare, chaque plugin avec son propre interrupteur.
    .title = Astuces…

command-tips-current =
    .description = L’astuce affichée en carte (son id, son titre, son texte et sa cible, null sans astuce), et où sont sa carte et sa cible.
    .title = L’astuce affichée

command-tips-dismiss =
    .description = Écarte une astuce pour de bon (`tip`, son id), par l’étape tips.dismiss.
    .title = Écarter une astuce

command-tips-gotIt =
    .description = Écarte pour de bon l’astuce affichée.
    .title = Compris

command-tips-list =
    .description = Toutes les astuces enregistrées : leur id, leur titre et leur texte en anglais, si elles sont contextuelles et si elles ont été écartées.
    .title = Lister les astuces

command-tips-next =
    .description = Affiche à la place l’astuce suivante que choisissent les règles.
    .title = Astuce suivante

command-tips-notNow =
    .description = Ferme l’astuce affichée ; elle pourra revenir un autre jour.
    .title = Pas maintenant

command-tree-filter =
    .description = Déplace le focus d’une arborescence vers son champ de filtre.
    .title = Filtrer l’arborescence

command-tips-off =
    .description = N’affiche plus d’astuces (le réglage tips.show).
    .title = Désactiver les astuces

command-tips-origin =
    .description = Active ou désactive (`on`) les astuces d’un plugin (`origin`, son id), sans toucher aux autres.
    .title = Activer ou désactiver les astuces d’un plugin

command-tips-reset =
    .description = Oublie quelles astuces ont été écartées et lesquelles ont été affichées aujourd’hui.
    .title = Afficher de nouveau toutes les astuces

command-tips-show =
    .description = Affiche l’astuce que choisissent les règles ici, en carte à côté de ce dont elle parle ; `tip`, un id, affiche celle-là.
    .title = Afficher une astuce

command-value-get =
    .description = Une valeur avec son descripteur (`path`).
    .title = Lire une valeur

command-value-list =
    .description = Les valeurs sous un préfixe de chemin (`prefix`).
    .title = Lister les valeurs

command-value-redo =
    .description = Rétablir la dernière modification annulée des valeurs.
    .title = Rétablir

command-value-reset =
    .description = Revenir à sa valeur par défaut (`path`).
    .title = Réinitialiser une valeur

command-value-set =
    .description = `path` ; `value`, `step`, `coarse`, `reset`, `top` ou `bottom` ; `force`, `if_seq`.
    .title = Modifier une valeur

command-value-undo =
    .description = Annuler la dernière modification des valeurs.
    .title = Annuler

command-view-interface-zoom-in =
    .description = Agrandit toute l’interface d’un cran.
    .title = Agrandir l’interface

command-view-interface-zoom-out =
    .description = Réduit toute l’interface d’un cran.
    .title = Réduire l’interface

command-terminal-clear =
    .description = Efface l’écran et l’historique (le programme continue).
    .title = Effacer le terminal

command-terminal-close =
    .description = Termine la session du terminal par `terminal.exit` (le programme est arrêté).
    .title = Fermer la session

command-terminal-copy =
    .description = Copie la sélection du terminal dans le presse-papiers.
    .title = Copier la sélection

command-terminal-read =
    .description = Le texte du terminal : son historique et son écran (ou les lignes `from_line` à `to_line`, à partir de 0, fin exclue ; `screen` pour l’écran seul), avec le curseur, la taille et l’état de la session.
    .title = Lire le terminal

command-terminal-restart =
    .description = Relance le programme du terminal par `terminal.spawn` (en fermant d’abord celui qui tourne).
    .title = Redémarrer

command-terminal-send =
    .description = Envoie `text` au programme par `terminal.input` (avec `enter`, suivi d’Entrée). Pas proposée aux agents sauf si l’application la leur propose (`AppBuilder::offer_command_to_agents`) : dans un shell, elle exécute ce qu’elle tape.
    .title = Envoyer une saisie

command-theme-counterpart =
    .description = L’autre variante de la paire générée à partir de celle éditée (couleurs en miroir : même teinte et même saturation, luminosité inversée ; alias et autres valeurs tels quels) : les modifications proposées, ou, avec `apply`, écrites en une seule modification.
    .title = Générer l’autre variante

command-theme-switch =
    .description = Édite l’autre variante, claire ou sombre, de la paire en cours d’édition, et l’affiche ; chaque variante garde ses modifications et son historique.
    .title = Basculer la variante éditée

command-view-interface-zoom-reset =
    .description = Rend à l’interface sa taille normale.
    .title = Taille normale de l’interface

command-view-side-bar-toggle =
    .description = Replie la barre latérale de début sur sa bande, ou la déplie.
    .title = Replier la barre latérale

command-view-theme-toggle-light-dark =
    .description = Affiche l’autre variante du thème, claire ou sombre, quand il en a une.
    .title = Basculer entre thème clair et sombre

command-workbench-arrangement-reset =
    .description = Remet les panneaux comme le modèle de la disposition actuelle les place.
    .title = Réinitialiser la disposition

command-workbench-arrangement-save =
    .description = Enregistre la place des panneaux sous un nom.
    .title = Enregistrer la disposition sous…

command-workbench-arrangement-switch =
    .description = Place les panneaux comme une disposition enregistrée ou un modèle.
    .title = Changer de disposition

command-workbench-leave-zen =
    .description = Affiche de nouveau tout l’établi.
    .title = Quitter le mode zen

command-workbench-move-to-window =
    .description = Déplace le panneau actif, ou `panel`, dans la fenêtre détachée qui contient `window`, comme onglet.
    .title = Déplacer vers la fenêtre

command-workbench-zen =
    .description = Affiche un seul panneau, en grand, dans sa fenêtre : `panel`, sinon le panneau actif s’il est une vue, sinon le choix de l’application, sinon l’onglet actif du centre. Ni barre de titre, de menus ou d’état, ni autre panneau. Échap en sort, et la disposition est comme avant.
    .title = Mode zen

egui-pop-admin-close = Fermer

egui-pop-admin-for-app = Cette application

egui-pop-admin-for-app-about = partout, sauf si une portée plus bas la fixe

egui-pop-admin-modified = modifié

egui-pop-admin-modified-count = Modifiés : { $count }

egui-pop-admin-no-widget = Aucun type de widget « { $kind } » n’est enregistré
egui-pop-admin-no-records = Rien ici pour l’instant.
egui-pop-admin-refreshing = Actualisation…
egui-pop-admin-detail-open = Détails : { $row }
egui-pop-admin-wizard-next = Suivant
egui-pop-admin-wizard-back = Précédent
egui-pop-admin-wizard-skip = Passer
egui-pop-admin-wizard-cancel = Annuler
egui-pop-admin-wizard-finish = Terminer
egui-pop-admin-wizard-steps = Étapes
egui-pop-admin-wizard-step-of = Étape { $n } sur { $count }, { $title }
egui-pop-admin-wizard-done = faite
egui-pop-admin-wizard-later = pas encore accessible
egui-pop-admin-wizard-optional = facultative
egui-pop-admin-wizard-summary = Récapitulatif
egui-pop-admin-wizard-summary-about = Vérifiez vos choix : Modifier revient à une étape.
egui-pop-admin-wizard-change = Modifier
egui-pop-admin-wizard-change-name = Modifier { $step }
egui-pop-admin-wizard-yes = Oui
egui-pop-admin-wizard-no = Non
egui-pop-admin-wizard-not-set = Non renseigné
egui-pop-admin-wizard-all = Tout
egui-pop-admin-wizard-no-choices = Rien à choisir.
egui-pop-admin-wizard-required = { $field } : obligatoire.
egui-pop-admin-wizard-below = { $field } : au moins { $min }.
egui-pop-admin-wizard-above = { $field } : au plus { $max }.
egui-pop-admin-wizard-not-a-choice = { $field } : choisissez parmi ce qui est proposé.
egui-pop-admin-wizard-cancel-title = Annuler « { $wizard } » ?
egui-pop-admin-wizard-cancel-text = Ce que vous avez saisi est perdu.
egui-pop-admin-wizard-cancel-verb = Abandonner
egui-pop-admin-section-gestures = Gestes du pointeur
egui-pop-admin-section-advanced = Avancé
egui-pop-admin-advanced-about = La fenêtre des réglages d’avant : tous les réglages et les raccourcis sur un seul formulaire où chercher.
egui-pop-admin-advanced-open = Ouvrir la fenêtre des réglages…

egui-pop-admin-origin-run = ligne de commande

egui-pop-admin-origin-tip = Cette valeur est fixée pour : { $origin }

egui-pop-admin-pop-in = Revenir dans la fenêtre

egui-pop-admin-pop-out = Détacher

egui-pop-admin-pop-out-tip = Déplacer les réglages dans une fenêtre à eux

egui-pop-admin-reset-section = Rétablir la section

egui-pop-admin-run-read-only = Fixé par la ligne de commande pour cette exécution : non modifiable ici

egui-pop-admin-session-only = Les changements faits ici ne durent que cette session : rien ne les garde.

egui-pop-admin-store-error = Réglages non gardés : { $error }

egui-pop-admin-scope-developer = Développement

egui-pop-admin-scope-general = Général

egui-pop-admin-scope-input = Saisie

egui-pop-admin-scope-interface = Interface

egui-pop-admin-scopes = Familles de réglages

egui-pop-admin-search-hint = Chercher dans tous les réglages

egui-pop-admin-sections = Sections
egui-pop-admin-nav-resize = Redimensionner les sections

egui-pop-admin-quick-title = Réglages rapides

egui-pop-admin-quick-hint = Chercher dans tous les réglages

egui-pop-admin-quick-marked = Souvent changés

egui-pop-admin-quick-recent = Changés récemment

egui-pop-admin-quick-none = Pas encore de réglages rapides : tapez pour chercher dans tous les réglages.

egui-pop-admin-quick-no-hit = Aucun réglage ne correspond.

egui-pop-admin-quick-open = Ouvrir dans les réglages

egui-pop-admin-quick-open-name = Ouvrir { $setting } dans les réglages

egui-pop-admin-focus = Réglages de

egui-pop-admin-focus-tip = À qui sont les valeurs que ces réglages montrent et changent. Un réglage sans ce niveau est celui de l’application, le même partout.

egui-pop-admin-set-for = Pour

egui-pop-admin-set-for-name = Où { $setting } est fixé

egui-pop-admin-set-for-tip = Où cette valeur s’applique. Quand plusieurs en ont une, la plus basse de la liste l’emporte :

egui-pop-admin-show-item = Montrer

egui-pop-admin-show-item-name = Montrer { $item } dans sa page

egui-pop-about-authors = Auteurs

egui-pop-about-copied = Copié.
egui-pop-report-intro = Rien n'a été envoyé. Ce signalement contient ce que l'application a fait ces { $minutes } dernières minutes, chemins et valeurs privées masqués. Relisez-le : le bouton le copie et ouvre la page du ticket, où vous le collez.
egui-pop-report-send = Copier et ouvrir le ticket

egui-pop-about-copy = Copier les informations de version

egui-pop-about-docs = Documentation

egui-pop-about-issues = Signaler un problème

egui-pop-about-licence = Licence

egui-pop-about-repository = Code source

egui-pop-about-title = À propos de { $application }

egui-pop-about-version = Version { $version }

egui-pop-about-website = Site web

egui-pop-agent-confirm-detail = Un agent demande une action difficile à annuler. Arguments : { $args }. Ne l’autorisez que si vous l’avez demandée.

egui-pop-agent-confirm-title = Laisser « { $agent } » exécuter « { $what } » ?

egui-pop-agent-confirm-verb = Exécuter

egui-pop-agent-pair-detail = Un programme de cet ordinateur demande à piloter cette application en tant que « { $id } », dans les limites que l’application accorde aux agents. Ne l’appairez que si vous l’avez lancé.

egui-pop-agent-pair-title = Appairer l’agent « { $name } » ?

egui-pop-agent-pair-verb = Appairer

egui-pop-agent-agents-section = Agents

egui-pop-agent-agents-about = Les programmes de cet ordinateur appairés pour piloter cette application, et ce que chacun peut faire. Les changements s’appliquent aussitôt.

egui-pop-agent-agents-paired = Agents appairés

egui-pop-agent-agents-defaults = Par défaut

egui-pop-agent-agents-empty = Aucun agent n’est appairé. Un agent demande à être appairé quand il se connecte, et vous l’approuvez alors.

egui-pop-agent-agents-col-name = Nom

egui-pop-agent-agents-col-id = Identifiant

egui-pop-agent-agents-col-paired = Appairé depuis

egui-pop-agent-agents-col-seen = Vu pour la dernière fois

egui-pop-agent-agents-col-connected = Connecté

egui-pop-agent-agents-col-access = Accès

egui-pop-agent-agents-col-details = Ce qu’il peut faire

egui-pop-agent-agents-col-who = Qui

egui-pop-agent-agents-access-help = Ce qu’il peut faire ; s’applique aussitôt.

egui-pop-agent-agents-col-private = Données privées

egui-pop-agent-agents-private-help = Lieux, personnes et chemins de fichiers dans ce qu’il lit ; désactivé, il ne les reçoit pas. S’applique aussitôt.

egui-pop-agent-agents-preset-read-only = Lecture seule

egui-pop-agent-agents-preset-editor = Éditeur

egui-pop-agent-agents-preset-full = Complet

egui-pop-agent-agents-preset-custom = Fixé par l’application

egui-pop-agent-agents-detail-read-only = Lit tout, ne change rien.

egui-pop-agent-agents-detail-editor = Exécute les commandes offertes aux agents, les destructives une fois que vous confirmez ; n’écrit aucune valeur directement ; aucune saisie dans l’interface.

egui-pop-agent-agents-detail-full = Tout ce que l’application permet aux agents, saisie dans l’interface comprise.

egui-pop-agent-agents-detail-custom = Commandes : { $commands }. Valeurs : { $values }. Saisie dans l’interface : { $ui }.

egui-pop-agent-agents-detail-custom-read = Lecture seule. Commandes : { $commands }.

egui-pop-agent-agents-none = aucune

egui-pop-agent-agents-yes = Oui

egui-pop-agent-agents-no = Non

egui-pop-agent-agents-connected-yes = Oui ({ $count })

egui-pop-agent-agents-never = Jamais

egui-pop-agent-agents-default-unpaired = Les clients non appairés

egui-pop-agent-agents-default-paired = Les agents appairés sans accès propre

egui-pop-agent-agents-revoke = Révoquer

egui-pop-agent-agents-revoke-title = Révoquer l’appairage de cet agent ?

egui-pop-agent-agents-revoke-text = Son jeton cesse de fonctionner et ses connexions ouvertes se ferment maintenant. Pour piloter de nouveau cette application, il devra être appairé de nouveau, avec votre accord.

egui-pop-area-activity-bar = la barre d’activité

egui-pop-area-bottom = le panneau du bas

egui-pop-area-center = le centre

egui-pop-area-end-side = la barre latérale de fin

egui-pop-area-resize = Redimensionner { $area }

egui-pop-area-start-side = la barre latérale de début

egui-pop-area-title-bottom = Panneau du bas

egui-pop-area-title-center = Centre

egui-pop-area-title-end-side = Barre latérale de fin

egui-pop-area-title-start-side = Barre latérale de début

egui-pop-busy = Occupé

egui-pop-cancel = Annuler

egui-pop-clipboard-as = Comme { $format }

egui-pop-clipboard-as-through = Comme { $format }, par { $transform }

egui-pop-clipboard-copied-stripped = Copié ; laissé de côté : { $what }

egui-pop-clipboard-cut-step = Couper { $title }

egui-pop-clipboard-loses = perd { $what }

egui-pop-clipboard-not-copied = Non copié : { $reason }

egui-pop-clipboard-not-pasted = Non collé : { $reason }

egui-pop-clipboard-only-part = Seulement { $part }

egui-pop-clipboard-paste-special = Collage spécial

egui-pop-clipboard-paste-step = Coller { $title }

egui-pop-clipboard-pasted-lossy = Collé ; perdu : { $what }

egui-pop-clipboard-text = texte

egui-pop-close = Fermer

egui-pop-command-label = { $category } : { $title }

egui-pop-command-with-change = { $title } { $change }

egui-pop-context-back-from-mode = Revenir de { $mode }

egui-pop-context-cannot-leave = { $mode } reste actif : { $reason }

egui-pop-context-dropped = Non restauré : { $frames }

egui-pop-context-go-there = Y aller

egui-pop-context-go-to = Aller à { $place }

egui-pop-context-here = Vous êtes dans { $place }

egui-pop-context-leave-mode = Quitter { $mode }

egui-pop-context-more-places = Lieux au-dessus

egui-pop-context-no-mode = Aucun

egui-pop-context-now-in = Maintenant dans { $place }

egui-pop-context-redone-in = Rétabli dans { $place }

egui-pop-context-refused = Pas maintenant : { $reason }

egui-pop-context-root = Accueil

egui-pop-context-undone-in = Annulé dans { $place }

egui-pop-crash-offer = { $app } s’est fermé de façon inattendue la dernière fois. Un rapport a été enregistré sur cet ordinateur ; rien n’a été envoyé.

egui-pop-crash-show = Afficher le rapport

egui-pop-devtools-arguments = Arguments

egui-pop-devtools-context-keys = Clés de contexte

egui-pop-devtools-focus-chain = Chaîne du focus

egui-pop-devtools-hook-by = { $kind } par { $owner }

egui-pop-devtools-mutates = { $action } (modifie)

egui-pop-devtools-no-hooks = aucun crochet

egui-pop-devtools-off = Les outils de développement sont désactivés (Réglages > Développement > Outils de développement).

egui-pop-devtools-overlays = Calques

egui-pop-devtools-press-a-key = Appuyez sur une touche liée à une commande : sa résolution s’affiche ici.

egui-pop-devtools-tab-collectors = Collecteurs

egui-pop-devtools-tab-focus = Focus

egui-pop-devtools-tab-journal = Journal

egui-pop-devtools-tab-keys = Touches

egui-pop-devtools-tab-scale = Échelle

egui-pop-devtools-tab-steps = Étapes

egui-pop-devtools-waiting = En attente de l’accord suivant après { $keys }

egui-pop-dialog-browse = Parcourir…

egui-pop-dialog-copied = Copié.

egui-pop-dialog-copy = Copier

egui-pop-dialog-details = Détails

egui-pop-dialog-filter = Filtrer

egui-pop-editors-close = Fermer la recherche

egui-pop-editors-code = Éditeur de code

egui-pop-editors-count = { $current } sur { $total }

egui-pop-editors-find = Rechercher

egui-pop-editors-goto = Aller à la ligne

egui-pop-editors-job-log = Journal de { $job }

egui-pop-editors-match-case = Respecter la casse

egui-pop-editors-next = Occurrence suivante

egui-pop-editors-no-results = Aucun résultat

egui-pop-editors-position = Ligne { $line }, colonne { $col }

egui-pop-editors-previous = Occurrence précédente

egui-pop-editors-regex = Expression régulière

egui-pop-editors-replace = Remplacer par

egui-pop-editors-replace-all = Tout remplacer

egui-pop-editors-replace-one = Remplacer

egui-pop-editors-terminal = Terminal

egui-pop-editors-terminal-closed = Session fermée

egui-pop-editors-terminal-ended = Processus terminé

egui-pop-editors-terminal-exited = Processus terminé avec le code { $code }

egui-pop-editors-terminal-refused = Non démarré : { $reason }

egui-pop-editors-text = Éditeur de texte

egui-pop-editors-toggle-replace = Afficher le remplacement

egui-pop-editors-whole-word = Mot entier

egui-pop-empty-window-back = Revenir au début

egui-pop-empty-window-body = Cette fenêtre n’avait rien à dessiner. Le journal dit ce qui la tenait.

egui-pop-empty-window-reset = Réinitialiser la disposition

egui-pop-empty-window-title = Rien à afficher ici

egui-pop-fault-body = Le reste de l’application fonctionne. Réessayez, ou signalez le message ci-dessous.

egui-pop-fault-title = { $name } a cessé de fonctionner

egui-pop-field-disabled = Indisponible : { $reason }

egui-pop-field-modified-default = Modifié par rapport à la valeur par défaut

egui-pop-field-modified-saved = Modifié depuis l’enregistrement

egui-pop-field-pending = En cours de vérification

egui-pop-field-required = Obligatoire

egui-pop-field-reset = Rétablir { $label } par défaut

egui-pop-files-all = Tous les fichiers

egui-pop-files-bookmark = Ajouter ce dossier aux favoris

egui-pop-files-bookmarks = Favoris

egui-pop-files-dimensions = Dimensions

egui-pop-files-filter = Filtrer, ou saisir un chemin

egui-pop-files-group = Grouper les fichiers

egui-pop-files-group-members = Groupé avec

egui-pop-files-group-stand-in = Aperçu tiré de { $name }

egui-pop-files-group-tip = Les fichiers qui vont ensemble forment une seule entrée, et la choisir donne le fichier principal ; désactivé, chacun a sa propre entrée

egui-pop-files-group-with = Groupé avec { $members }

egui-pop-files-hidden = Fichiers cachés

egui-pop-files-home = Dossier personnel
egui-pop-files-desktop = Bureau
egui-pop-files-documents = Documents
egui-pop-files-downloads = Téléchargements
egui-pop-files-pictures = Images
egui-pop-files-music = Musique
egui-pop-files-videos = Vidéos
egui-pop-files-devices = Périphériques
egui-pop-files-place-dimmed = Indisponible
egui-pop-files-places = Emplacements
egui-pop-files-rename-bookmark = Renommer…
egui-pop-files-move-up = Monter
egui-pop-files-move-down = Descendre
egui-pop-files-bookmark-name = Nom du favori
egui-pop-files-folder-opened = { $folder }, entrées : { $count }
egui-pop-files-entries-of = Fichiers de { $folder }

egui-pop-files-items = Éléments

egui-pop-files-modified = Modifié

egui-pop-files-name = Nom du fichier, ou un chemin

egui-pop-files-open = Ouvrir

egui-pop-files-pages = Pages
egui-pop-files-taken = Prise de vue
egui-pop-files-camera = Appareil
egui-pop-files-lens = Objectif
egui-pop-files-exposure = Exposition
egui-pop-files-focal-length = Focale
egui-pop-files-rating = Note
egui-pop-files-rating-value = { $stars } sur 5

egui-pop-files-preview = Aperçu

egui-pop-files-preview-resize = Redimensionner l'aperçu

egui-pop-files-preview-failed = L’aperçu a échoué

egui-pop-files-preview-loading = Chargement de l’aperçu…

egui-pop-files-preview-none = Pas d’aperçu

egui-pop-files-view-list = Liste

egui-pop-files-view-grid = Grille

egui-pop-files-thumbnail-size = Taille des vignettes

egui-pop-files-modes = Mode d’affichage

egui-pop-files-mode-details = Détails

egui-pop-files-mode-columns = Colonnes

egui-pop-files-mode-filmstrip = Pellicule

egui-pop-files-mode-carousel = Carrousel

egui-pop-files-mode-agenda = Agenda

egui-pop-files-mode-library = Grille de photothèque

egui-pop-files-agenda-undated = Sans date

egui-pop-files-preview-of = Aperçu de { $name }

egui-pop-files-quick-look = Coup d’œil : { $name }

egui-pop-files-agenda-day = Jour

egui-pop-files-agenda-month = Mois

egui-pop-files-agenda-year = Année

egui-pop-files-listing = Lecture…

egui-pop-files-drop-here = Déposez les fichiers ici

egui-pop-files-drop-into = Déposer dans { $name }

egui-pop-files-drop-nowhere = Rien ici ne prend de fichiers

egui-pop-files-drop-refused = Impossible de déposer ici

egui-pop-files-mode-thumbnails = Vignettes

egui-pop-files-crumb-open = Ouvrir le dossier { $name }

egui-pop-files-crumb-current = Le dossier affiché

egui-pop-files-crumb-subfolders = Sous-dossiers de { $name }

egui-pop-files-crumb-collapsed = Dossiers au-dessus

egui-pop-files-crumb-none = Aucun sous-dossier

egui-pop-files-crumb-unreadable = Ce dossier ne peut pas être lu

egui-pop-files-column-name = Nom

egui-pop-files-column-size = Taille

egui-pop-files-column-modified = Modifié

egui-pop-files-column-type = Type

egui-pop-files-column-taken = Prise de vue

egui-pop-files-sort-by = Trier par

egui-pop-files-kind-folder = Dossier

egui-pop-files-kind-file = Fichier

egui-pop-files-sorted-up = { $column }, tri croissant

egui-pop-files-sorted-down = { $column }, tri décroissant

egui-pop-files-sort-ranked = Tant que le champ filtre, les meilleures correspondances viennent d’abord

egui-pop-files-folders-first = Dossiers d’abord

egui-pop-files-selected = Sélection : { $count }

egui-pop-files-selected-not-shown = Sélection : { $count } ({ $hidden } non affichés)

egui-pop-files-select-folder = { $name } est un dossier : il n’est pas sélectionné avec les fichiers, Entrée y entre

egui-pop-files-select-all-none = Aucun fichier affiché à sélectionner

egui-pop-files-open-one-file = Ouvrir 1 fichier

egui-pop-files-open-files = Ouvrir { $count } fichiers

egui-pop-files-choose-named = Choisir « { $name } »

egui-pop-files-readout-file = Fichier : { $name }

egui-pop-files-readout-enter = Entre dans { $name }

egui-pop-files-readout-save = { $name } dans { $folder }

egui-pop-files-name-needed = Saisissez un nom sous lequel enregistrer

egui-pop-files-nothing-to-open = Rien à ouvrir ici

egui-pop-files-empty-folder = Dossier vide

egui-pop-files-no-subfolders = Aucun dossier ici

egui-pop-files-no-results = Aucun résultat

egui-pop-files-no-results-for = Rien dans ce dossier ne correspond à « { $text } »

egui-pop-files-no-results-type = Aucun fichier de ce type : { $filter }

egui-pop-files-clear-filter = Effacer le filtre

egui-pop-files-show-all = Afficher tous les fichiers

egui-pop-files-unreadable = Illisible

egui-pop-files-retry = Réessayer

egui-pop-files-go-up = Remonter

egui-pop-files-recent = Récents

egui-pop-files-save = Enregistrer

egui-pop-files-new-folder = Nouveau dossier

egui-pop-files-folder-name = Nom du dossier

egui-pop-files-create = Créer

egui-pop-files-folder-name-empty = Saisissez un nom pour le dossier

egui-pop-files-folder-name-invalid = { $name } ne peut pas nommer un dossier : saisissez un seul nom, sans chemin

egui-pop-files-folder-exists = { $name } existe déjà

egui-pop-files-folder-failed = Impossible de créer { $name } : { $reason }

egui-pop-files-folder-read-only = Ces fichiers sont en lecture seule : impossible de créer un dossier ici

egui-pop-files-replace-title = Remplacer { $name } ?

egui-pop-files-replace-detail = Ce fichier existe déjà dans { $folder }. Le remplacer écrase son contenu.

egui-pop-files-replace = Remplacer

egui-pop-files-replace-no-dialogs = { $name } existe déjà, et aucune boîte de dialogue ne peut demander s’il faut le remplacer : choisissez un autre nom

egui-pop-files-size = Taille

egui-pop-files-type = Type de fichier

egui-pop-files-unbookmark = Retirer des favoris

egui-pop-fonts-numbers = Les valeurs alignent leurs chiffres :

egui-pop-fonts-origin-bundled = Fournie avec egui

egui-pop-fonts-origin-file = Un de vos fichiers de police

egui-pop-fonts-origin-registered = Fournie avec l’application

egui-pop-fonts-origin-system = Installée sur le système

egui-pop-fonts-picker-hint = Chaque famille est dessinée dans sa propre police, sauf celles du système ; laissez le pointeur sur l’une d’elles pour la prévisualiser ci-dessous.

egui-pop-fonts-preview = Aperçu

egui-pop-fonts-themes = Celle du thème

egui-pop-frame-exit-fullscreen = Quitter le plein écran

egui-pop-frame-logo = Logo de { $application }

egui-pop-frame-maximize = Agrandir

egui-pop-frame-minimize = Réduire

egui-pop-frame-restore = Restaurer

egui-pop-frame-window-menu = Menu de la fenêtre

egui-pop-history-by = { $label } ({ $origin })

egui-pop-history-delete-snapshot = Supprimer l’instantané

egui-pop-history-jump = Revenir ou avancer jusqu’à cette étape

egui-pop-history-none = Aucun historique

egui-pop-history-nothing-focused = Rien à annuler ici : cliquez d’abord sur une vue

egui-pop-history-nothing-focused-redo = Rien à rétablir ici : cliquez d’abord sur une vue

egui-pop-history-preview-change = { $what } : { $then } (maintenant { $now })

egui-pop-history-replaced = { $label } (remplacée)

egui-pop-history-restore = Restaurer

egui-pop-history-restore-hint = Revenir à cet instantané (une nouvelle étape)

egui-pop-history-show-replaced = Afficher les étapes remplacées

egui-pop-history-snapshot-name = Instantané { $n }

egui-pop-history-snapshot-pending = { $name } (pas encore enregistré)

egui-pop-history-snapshot-pending-hint = Gardé au prochain enregistrement ; perdu si l’application quitte avant

egui-pop-history-snapshots = Instantanés

egui-pop-history-start = Début

egui-pop-history-take-snapshot = Prendre un instantané

egui-pop-history-undo-this = Annuler cette étape

egui-pop-indicator-changed = Modifié par rapport à sa valeur par défaut

egui-pop-indicator-done = Terminé

egui-pop-indicator-error = Erreur

egui-pop-indicator-failed = Échec

egui-pop-indicator-held = Tenu par { $by }

egui-pop-indicator-invalid = Non valide

egui-pop-indicator-mixed = Mixte

egui-pop-indicator-modified = Modifié

egui-pop-indicator-moved = Déplacé par { $by }

egui-pop-indicator-no-color = Aucune couleur

egui-pop-indicator-off = Éteint

egui-pop-indicator-on = Allumé

egui-pop-indicator-percent = { $percent } %

egui-pop-indicator-pinned = Épinglé

egui-pop-indicator-required = Obligatoire

egui-pop-indicator-warning = Avertissement

egui-pop-input-choices = { $label }, choix

egui-pop-input-clear = Effacer { $label }

egui-pop-input-more = { $label }, plus

egui-pop-inspect-button = Inspecter un élément

egui-pop-inspect-copied = Copié.

egui-pop-inspect-copy = Copier

egui-pop-inspect-report = Signaler…

egui-pop-inspect-report-hover = Ouvre un nouveau ticket dans le navigateur avec cet élément, les informations de version et la plateforme.

egui-pop-inspect-hint = Inspection : cliquez sur un élément, ou déplacez-vous avec Tab et les flèches puis appuyez sur Entrée. Échap pour sortir.

egui-pop-inspect-pick-another = En choisir un autre

egui-pop-inspect-title = Élément inspecté

egui-pop-job-action-name = { $action } : { $job }

egui-pop-job-actions-name = Actions : { $job }

egui-pop-job-asked = { $state }, en attente de l’hôte

egui-pop-job-cancelled = annulée

egui-pop-job-cancelling = annulation en cours

egui-pop-job-dismiss = Retirer

egui-pop-job-done = terminée

egui-pop-job-eta-minutes = environ { $n } min restantes

egui-pop-job-eta-seconds = environ { $n } s restantes

egui-pop-job-failed = échouée

egui-pop-job-hide-log = Masquer le journal de { $job }

egui-pop-job-no-log = Pas encore de journal.

egui-pop-job-of = { $done } sur { $total }

egui-pop-job-open = Ouvrir

egui-pop-job-orphaned = { $state }, son plugin { $plugin } est désactivé

egui-pop-job-pause = Pause

egui-pop-job-paused = en pause

egui-pop-job-queued = en file d’attente

egui-pop-job-refused = Refusé : { $error }

egui-pop-job-resume = Reprendre

egui-pop-job-row-name = { $job }, { $state }

egui-pop-job-running = en cours

egui-pop-job-show-log = Afficher le journal de { $job }

egui-pop-job-waiting = en attente

egui-pop-jobs-active = Tâches : { $count }

egui-pop-jobs-active-percent = Tâches : { $count } ({ $percent } %)

egui-pop-jobs-clear = Effacer les terminées

egui-pop-jobs-failed = Échecs : { $count }

egui-pop-jobs-filter = Filtrer les tâches

egui-pop-jobs-filter-source = Afficher { $source }

egui-pop-jobs-filter-state = Afficher : { $state }

egui-pop-jobs-history = Historique

egui-pop-jobs-none = Aucune tâche.

egui-pop-jobs-open-panel = Ouvrir le panneau

egui-pop-jobs-state-active = En cours

egui-pop-jobs-state-all = Toutes

egui-pop-jobs-state-done = Terminées

egui-pop-jobs-state-failed = Échouées

egui-pop-jobs-column-state = État

egui-pop-jobs-column-job = Tâche

egui-pop-jobs-column-progress = Progression

egui-pop-jobs-column-when = Quand

egui-pop-jobs-column-duration = Durée

egui-pop-jobs-column-actions = Actions

egui-pop-jobs-when-now = à l’instant

egui-pop-jobs-when-minutes = il y a { $n } min

egui-pop-jobs-duration-seconds = { $s } s

egui-pop-jobs-duration-minutes = { $m } min { $s } s

egui-pop-jobs-duration-hours = { $h } h { $m } min

egui-pop-jobs-runs = ×{ $count }

egui-pop-jobs-runs-show = Afficher les { $count } exécutions de { $job }

egui-pop-jobs-runs-hide = Masquer les exécutions de { $job }

egui-pop-jobs-title = Tâches

egui-pop-links-confirm-agent = { $agent } demande à ouvrir ceci

egui-pop-links-confirm-content = Ce lien vient du contenu, pas de l’application.

egui-pop-links-confirm-disguised = Son texte disait { $label }, mais il mène ailleurs.

egui-pop-links-confirm-file = Ouvrir ce fichier ?

egui-pop-links-confirm-reveal = Afficher ce fichier dans son dossier ?

egui-pop-links-confirm-title = Ouvrir ce lien ?

egui-pop-links-copy = Copier le lien

egui-pop-links-host = Hôte : { $host }

egui-pop-links-not-opened = Non ouvert : { $reason }

egui-pop-links-open = Ouvrir

egui-pop-links-open-outside = Ouvrir à l’extérieur

egui-pop-links-reveal = Afficher dans le dossier

egui-pop-links-trust = Faire confiance à { $host } pour cette session

egui-pop-loading = Chargement

egui-pop-menu-does-not-apply = Ne s’applique pas ici ({ $when })

egui-pop-menu-empty = (vide)

egui-pop-menu-in-window = Seulement dans la fenêtre { $window }

egui-pop-menu-last-run-failed = Le dernier lancement a échoué : { $error }

egui-pop-menu-main = Menu principal

egui-pop-menu-more = Autres menus

egui-pop-shortcuts-dormant = Touches en sommeil

egui-pop-shortcuts-dormant-note = Le plugin de leur commande est désactivé : ces touches ne font rien jusqu’à son retour.

egui-pop-shortcuts-dormant-plugin = en sommeil : le plugin { $plugin } est désactivé

egui-pop-toolbar-more = Autres outils

egui-pop-toolbar-more-in = Autres outils : { $toolbar }

egui-pop-toolbar-with-key = { $action } ({ $keys })

egui-pop-menu-no-command = Pas de commande `{ $id }`

egui-pop-menu-not-available = Indisponible ici

egui-pop-menu-running = En cours…

egui-pop-menu-too-deep = `{ $menu }` est imbriqué trop profondément

egui-pop-nothing-matches = Aucun résultat.

egui-pop-ok = OK

egui-pop-palette-argument-help = Argument { $at } sur { $count }. Entrée : suivant ; vide : { $example } ; Échap : retour.

egui-pop-palette-argument-title = { $command } : { $argument }

egui-pop-palette-close = Fermer { $palette }

egui-pop-palette-close-group = Fermer le groupe

egui-pop-palette-drag-hold-to-dock = Maintenez { $keys } pour ancrer

egui-pop-palette-drag-hold-to-float = Maintenez { $keys } pour déplacer sans ancrer

egui-pop-palette-drag-release-to-move = Relâchez { $keys } pour seulement déplacer

egui-pop-palette-drag-rest = Restez ici pour ancrer

egui-pop-palette-group-menu = Menu de { $palette }

egui-pop-palette-hint = Tapez une commande

egui-pop-palette-no-match = Aucune commande ne correspond.
egui-pop-palette-pick-no-match = Rien ne correspond.

egui-pop-palette-not-bool = `{ $input }` n’est ni true ni false

egui-pop-palette-not-json = pas du JSON : { $error }

egui-pop-palette-not-number = `{ $input }` n’est pas un nombre

egui-pop-palette-pin = Épingler { $palette }

egui-pop-palette-recent = récent

egui-pop-palette-recent-keys = récent  { $keys }

egui-pop-palette-roll-down = Dérouler { $palette }

egui-pop-palette-roll-up = Enrouler { $palette }

egui-pop-palette-title = Palette de commandes

egui-pop-palette-unpin = Désépingler { $palette }

egui-pop-panel-focus-description = Affiche le panneau { $panel } et lui donne le clavier.

egui-pop-panel-focus-title = Aller à { $panel }

egui-pop-panel-kind-control = Modifie votre travail

egui-pop-panel-kind-mixed = Certaines parties modifient votre travail

egui-pop-panel-state-failed = Échec de la mise à jour : { $reason }

egui-pop-panel-state-updating = Mise à jour…

egui-pop-panel-toggle-description = Rouvre le panneau { $panel } à sa place, ou le ferme.

egui-pop-panel-toggle-title = Afficher ou masquer { $panel }

egui-pop-picker-choose-folder = Choisir ce dossier

egui-pop-picker-close = Fermer le sélecteur

egui-pop-picker-up = Dossier parent

egui-pop-rating = Note

egui-pop-rating-clear = Effacer la note

egui-pop-rating-set = Noter { $stars } sur 5

egui-pop-rating-value = { $stars } sur 5

egui-pop-reset = Réinitialiser

egui-pop-retry = Réessayer

egui-pop-scrollable-content = Contenu défilant

egui-pop-section-resize = Redimensionner { $section }

egui-pop-segmented-more = Autres choix : { $control }

egui-pop-note-copy = Copier

egui-pop-note-copied = Copié.

egui-pop-note-details = Détails

egui-pop-note-info = Information

egui-pop-note-success = Réussite

egui-pop-note-warning = Avertissement

egui-pop-note-error = Erreur

egui-pop-fold-toggle = Afficher ou masquer { $item }

egui-pop-dialog-resize = Redimensionner { $dialog }

egui-pop-settings-at-default = { $setting } est à sa valeur par défaut

egui-pop-settings-fonts = Polices

egui-pop-settings-nothing-to-redo = Rien à rétablir dans les réglages

egui-pop-settings-nothing-to-undo = Rien à annuler dans les réglages

egui-pop-settings-open-page = Ouvrir

egui-pop-settings-open-page-name = Ouvrir la page { $page }

egui-pop-settings-page-at-default = { $page } est à ses valeurs par défaut

egui-pop-settings-redo = Rétablir

egui-pop-settings-redo-name = Rétablir dans les réglages

egui-pop-settings-redo-step = Rétablir { $change } (les réglages seulement)

egui-pop-settings-reset-page = Réinitialiser la page

egui-pop-settings-reset-page-name = Réinitialiser { $page }

egui-pop-settings-reset-setting = Réinitialiser { $setting }

egui-pop-settings-search-hint = Chercher dans les réglages et les raccourcis

egui-pop-settings-shortcuts = Raccourcis clavier

egui-pop-settings-title = Réglages

egui-pop-settings-undo = Annuler

egui-pop-settings-undo-name = Annuler dans les réglages

egui-pop-settings-undo-step = Annuler { $change } (les réglages seulement)

egui-pop-shortcuts-also-bound = { $keys } est aussi lié à { $command }

egui-pop-shortcuts-bound-to = Lié à { $keys }

egui-pop-shortcuts-change = Modifier

egui-pop-shortcuts-change-name = Modifier les touches de { $command }

egui-pop-shortcuts-conflict-in-scope = { $keys } dans { $scope } : { $loser } cède à { $winner }

egui-pop-shortcuts-conflicts = Conflits

egui-pop-shortcuts-default-name = Touches par défaut de { $command }

egui-pop-shortcuts-from-user = utilisateur

egui-pop-shortcuts-from-workspace = espace de travail

egui-pop-shortcuts-key-from = { $keys } ({ $source })

egui-pop-shortcuts-key-in = { $keys } dans { $scope }

egui-pop-shortcuts-scope-main-window = la fenêtre principale

egui-pop-shortcuts-scope-window = la fenêtre { $window }

egui-pop-shortcuts-scope-panel = le panneau { $panel }

egui-pop-shortcuts-goes-to = { $keys } va à { $command }

egui-pop-shortcuts-system-failed = { $keys } ne fonctionne pas hors de la fenêtre : { $reason }

egui-pop-shortcuts-system-no-plugin = { $keys } ne fonctionne que dans la fenêtre : aucun plugin n'enregistre de raccourcis globaux

egui-pop-shortcuts-system-on = { $keys } fonctionne aussi hors de la fenêtre

egui-pop-shortcuts-system-pending = { $keys } hors de la fenêtre : en attente du bureau

egui-pop-shortcuts-system-unavailable = { $keys } ne fonctionne que dans la fenêtre : { $reason }

egui-pop-shortcuts-target = Les touches changées ici valent pour

egui-pop-shortcuts-target-user = tous les espaces de travail (vos touches)

egui-pop-shortcuts-target-workspace = cet espace de travail

egui-pop-shortcuts-no-key = Aucune touche

egui-pop-shortcuts-no-key-name = Retirer toutes les touches de { $command }

egui-pop-shortcuts-press-new-keys = Appuyez sur les nouvelles touches de { $command }. Échap : annuler ; Retour arrière : aucune touche.

egui-pop-shortcuts-press-to-search = Appuyez sur les touches à chercher. Échap : annuler.

egui-pop-shortcuts-search-by-key = Chercher par touche

egui-pop-shortcuts-show-all = Afficher toutes les commandes

egui-pop-slider-entry = { $label }, valeur saisie

egui-pop-slider-maximum = { $label }, maximum

egui-pop-slider-minimum = { $label }, minimum

egui-pop-slider-type-value = Saisir une valeur

egui-pop-number-increase = Augmenter { $label }

egui-pop-number-decrease = Diminuer { $label }

egui-pop-number-not-a-number = Ce n’est pas un nombre

egui-pop-number-whole = Un nombre entier est attendu

egui-pop-number-out-of-range = Entre { $min } et { $max }

egui-pop-status-announce = { $item } : { $state }

egui-pop-status-errors = Erreurs : { $count }

egui-pop-status-hide = Masquer { $item }

egui-pop-status-more = Autres éléments d’état

egui-pop-status-move-end = Déplacer vers la fin

egui-pop-status-move-start = Déplacer vers le début

egui-pop-status-show = Afficher { $item }

egui-pop-status-warnings = Avertissements : { $count }

egui-pop-theme-editor-accent = Accent et focus

egui-pop-theme-editor-add = Ajouter

egui-pop-theme-editor-add-family-to = Une famille à ajouter à { $role }

egui-pop-theme-editor-add-font-file = Ajouter un fichier de police

egui-pop-theme-editor-adjust-of = Ajuster { $token }

egui-pop-theme-editor-alias-of = Alias de { $token }

egui-pop-theme-editor-apply = Appliquer

egui-pop-theme-editor-apply-fonts = Appliquer les polices

egui-pop-theme-editor-apply-fonts-hint = Reconstruit l’atlas des polices une fois, et applique le thème en cours d’édition.

egui-pop-theme-editor-borders = Bordures

egui-pop-theme-editor-cancel-fonts = Annuler les modifications des polices

egui-pop-theme-editor-change-of = La modification de { $token }

egui-pop-theme-editor-changed-count = Jetons modifiés : { $count }

egui-pop-theme-editor-components = Composants

egui-pop-theme-editor-contrast = Contraste

egui-pop-theme-editor-dark = Sombre

egui-pop-theme-editor-discard = Abandonner

egui-pop-theme-editor-edited = modifié

egui-pop-theme-editor-export = Exporter

egui-pop-theme-editor-fail = échec

egui-pop-theme-editor-families = Familles

egui-pop-theme-editor-families-hint = Par ordre de priorité : la première trouvée dessine, les autres la complètent.

egui-pop-theme-editor-family-missing = Absente ici : la famille suivante est utilisée

egui-pop-theme-editor-family-mono = Valeurs et code (font.family.mono)

egui-pop-theme-editor-family-ui = Texte de l’interface (font.family.ui)

egui-pop-theme-editor-file = Exporter et importer

egui-pop-theme-editor-file-text = Fichier de thème (.tokens.json)

egui-pop-theme-editor-filter = Filtrer les jetons

egui-pop-theme-editor-font-added = { $family } { $weight } ajoutée ; appliquez pour l’utiliser.

egui-pop-theme-editor-font-files = Fichiers de police

egui-pop-theme-editor-font-sample = Échantillon

egui-pop-theme-editor-font-sample-hint = Dessiné avec les polices modifiées, avant qu’elles soient appliquées ; laissez le pointeur sur une famille pour la prévisualiser en premier.

egui-pop-theme-editor-font-sample-text = Portez ce vieux whisky au juge blond qui fume. 0123456789

egui-pop-theme-editor-for-mono = Pour la chasse fixe

egui-pop-theme-editor-for-ui = Pour l’interface

egui-pop-theme-editor-generate = Générer { $scale }

egui-pop-theme-editor-generate-title = Générer cette gamme à partir d’une couleur

egui-pop-theme-editor-generate-variant = Écrite dans la variante éditée seulement ; l’autre garde sa propre gamme (basculez vers elle, ou générez l’autre variante).

egui-pop-theme-editor-generated = { $count } jetons de { $scale } générés ; une seule annulation les reprend.

egui-pop-theme-editor-from = Comme dans { $theme }

egui-pop-theme-editor-hex-of = Hexadécimal de { $token }

egui-pop-theme-editor-import = Importer

egui-pop-theme-editor-imported = Importé sur { $theme }.

egui-pop-theme-editor-installed = Familles installées

egui-pop-theme-editor-installed-hint = Laissez le pointeur sur une famille pour la prévisualiser ; choisissez-en une pour la mettre en premier. Un thème la nomme par son nom de famille : là où elle manque, la famille suivante de sa liste est utilisée.

egui-pop-theme-editor-lc-hint = Contraste de luminosité APCA, pour information : 60 pour du texte ordinaire, 75 pour du texte courant ; le thème est vérifié selon les WCAG.

egui-pop-theme-editor-light = Clair

egui-pop-theme-editor-missing = Le plugin de l’éditeur de thème n’est pas branché.

egui-pop-theme-editor-move-down = Descendre { $family }

egui-pop-theme-editor-move-up = Monter { $family }

egui-pop-theme-editor-name = Nom du thème

egui-pop-theme-editor-no-family-matches = Aucune famille ne correspond.

egui-pop-theme-editor-no-font-files = Aucun fichier de police ajouté.

egui-pop-theme-editor-no-pairs = Aucune paire de contraste n’utilise ce jeton.

egui-pop-theme-editor-not-a-value = Ni une valeur de type { $type }, ni l’alias d’un jeton

egui-pop-theme-editor-not-applicable = s.o.

egui-pop-theme-editor-not-applied = Pas encore appliqué : seul ce volet montre le brouillon.

egui-pop-theme-editor-open-file = Ouvrir un fichier

egui-pop-theme-editor-other = Générer l’autre variante

egui-pop-theme-editor-other-apply = Appliquer à { $theme }

egui-pop-theme-editor-other-cancel = Annuler

egui-pop-theme-editor-other-hint = Propose { $theme } à partir de cette variante : couleurs en miroir (même teinte et même saturation, luminosité inversée), alias et autres valeurs tels quels. Rien ne change avant d’appliquer.

egui-pop-theme-editor-other-none = Rien à changer : { $theme } correspond déjà à cette variante.

egui-pop-theme-editor-other-previewed = Le volet d’aperçu montre la proposition.

egui-pop-theme-editor-other-title = Proposition pour { $theme }

egui-pop-theme-editor-other-written = { $count } jetons de { $theme } écrits ; une annulation dans cette variante les reprend.

egui-pop-theme-editor-own = Modifié dans ce thème

egui-pop-theme-editor-pair = Paire

egui-pop-theme-editor-pair-on = { $foreground } sur { $background }

egui-pop-theme-editor-palette = Palette

egui-pop-theme-editor-pass = réussi

egui-pop-theme-editor-pick = Choisissez un jeton dans la liste.

egui-pop-theme-editor-preview = Aperçu

egui-pop-theme-editor-preview-only = Aperçu seulement

egui-pop-theme-editor-preview-only-hint = Les changements restent dans le volet d’aperçu jusqu’à ce qu’ils soient appliqués ; le reste de la fenêtre garde le thème installé.

egui-pop-theme-editor-problems = Problèmes dans ce thème

egui-pop-theme-editor-ratio = Rapport

egui-pop-theme-editor-redo = Rétablir

egui-pop-theme-editor-remove-family = Retirer { $family }

egui-pop-theme-editor-remove-font-file = Retirer le fichier de { $family }

egui-pop-theme-editor-reset = Revenir à { $theme }

egui-pop-theme-editor-sample-button = Un bouton

egui-pop-theme-editor-sample-checkbox = Une case à cocher

egui-pop-theme-editor-sample-danger = Supprimer

egui-pop-theme-editor-sample-disabled = Désactivé

egui-pop-theme-editor-sample-field = Un champ

egui-pop-theme-editor-sample-heading = Un titre

egui-pop-theme-editor-sample-muted = Du texte discret, pour les indications et les détails.

egui-pop-theme-editor-sample-option-a = Une option

egui-pop-theme-editor-sample-option-b = Une autre

egui-pop-theme-editor-sample-primary = Principal

egui-pop-theme-editor-sample-selected = Une ligne sélectionnée

egui-pop-theme-editor-sample-slider = Un curseur

egui-pop-theme-editor-sample-text = Du texte courant, comme l’essentiel d’une interface.

egui-pop-theme-editor-save-file = Enregistrer dans un fichier

egui-pop-theme-editor-saved = Enregistré dans { $path }.

egui-pop-theme-editor-search-families = Rechercher les familles

egui-pop-theme-editor-seed-clamped = Trop sombre, trop claire ou trop vive pour une gamme : { $color } est utilisée.

egui-pop-theme-editor-seed-hex-of = Hexadécimal de la couleur source de { $scale }

egui-pop-theme-editor-seed-of = Couleur source de { $scale }

egui-pop-theme-editor-shape = Forme, espace, texte et mouvement

egui-pop-theme-editor-skipped = Laissés de côté : { $tokens }.

egui-pop-theme-editor-start = Partir de

egui-pop-theme-editor-states = États

egui-pop-theme-editor-step = Modifier { $token }

egui-pop-theme-editor-step-many = Modifier { $token } et { $more } autres

egui-pop-theme-editor-surfaces = Surfaces

egui-pop-theme-editor-tab-fonts = Polices

egui-pop-theme-editor-tab-tokens = Jetons

egui-pop-theme-editor-text = Texte

egui-pop-theme-editor-theme-needs = Ce thème exige

egui-pop-theme-editor-type = Type : { $type }

egui-pop-theme-editor-undo = Annuler

egui-pop-theme-editor-value = Valeur

egui-pop-theme-editor-value-of = Valeur de { $token }

egui-pop-theme-editor-variant = Variante éditée

egui-pop-theme-editor-variant-hint = Les variantes claire et sombre sont éditées en paire, chacune avec ses modifications et son historique : basculer affiche et édite l’autre.

egui-pop-theme-editor-warnings = Lu avec des avertissements : { $warnings }.

egui-pop-tips-at = { $at } sur { $count }

egui-pop-tips-browser = Astuces

egui-pop-tips-did-you-know = Le saviez-vous ?

egui-pop-tips-dont-show = Ne plus afficher

egui-pop-tips-got-it = Compris

egui-pop-tips-got-it-name = Compris : ne plus afficher { $tip }

egui-pop-tips-hint = Astuce

egui-pop-tips-next = Astuce suivante

egui-pop-tips-no-more = Plus d’astuces

egui-pop-tips-none = Aucune astuce n’est déclarée.

egui-pop-tips-not-now = Pas maintenant

egui-pop-tips-of-the-day = Astuce du jour

egui-pop-tips-origin-on = Afficher ces astuces

egui-pop-tips-origin-on-name = Afficher les astuces de { $origin }

egui-pop-tips-previous = Astuce précédente

egui-pop-tips-show = Afficher

egui-pop-tips-show-name = Afficher l’astuce { $tip }

egui-pop-tips-state-dismissed = Écartée

egui-pop-tips-state-used = Sa commande a servi

egui-pop-toast-action-gone = Son plugin { $plugin } est déconnecté

egui-pop-toast-close = Fermer : { $text }

egui-pop-toast-copy = Copier : { $text }

egui-pop-command-failed = { $command } n’a pas abouti

egui-pop-notice-close = Fermer : { $text }

egui-pop-notices-title = Notifications

egui-pop-notices-errors-one = 1 erreur

egui-pop-notices-errors = { $count } erreurs

egui-pop-notices-warnings-one = 1 avertissement

egui-pop-notices-warnings = { $count } avertissements

egui-pop-notices-unseen = Pas encore vus : { $counts }

egui-pop-notices-none-unseen = Aucune nouvelle erreur ni aucun nouvel avertissement

egui-pop-notices-empty = Aucune notification.

egui-pop-notices-severity = Gravité

egui-pop-notices-all-severities = Toutes les gravités

egui-pop-notices-origin = Origine

egui-pop-notices-all-origins = Toutes les origines

egui-pop-notices-node = Nœud

egui-pop-notices-all-nodes = Tous les nœuds

egui-pop-notices-search = Rechercher dans les notifications

egui-pop-notices-origin-user = Vous

egui-pop-notices-origin-background = Arrière-plan

egui-pop-notices-origin-node = Autres nœuds

egui-pop-notices-origin-system = Système

egui-pop-notices-mark-seen = Tout marquer comme vu

egui-pop-notices-copy-all = Tout copier

egui-pop-notices-clear-seen = Effacer les vues

egui-pop-notices-dismiss = Retirer : { $text }

egui-pop-notices-resolved = Résolu

egui-pop-toast-error = Erreur

egui-pop-toast-info = Information

egui-pop-toast-success = Terminé

egui-pop-toast-warning = Avertissement

egui-pop-value-held-by = En cours de modification par { $origin }

egui-pop-value-missing = aucune valeur à `{ $path }`

egui-pop-value-read-only = Lecture seule

egui-pop-viewport-curve-value = { $points } points

egui-pop-viewport-curve-value-selected = point { $point } sur { $points } : entrée { $input } %, sortie { $output } %

egui-pop-viewport-curve-editor = Éditeur de courbe

egui-pop-viewport-curve-secondary-click = Supprime le point sous le pointeur

egui-pop-viewport-graph-add-node = Ajouter un nœud

egui-pop-viewport-graph-collapse = Replier { $node }

egui-pop-viewport-graph-connected = { $from } relié à { $to }

egui-pop-viewport-graph-delete = Supprimer

egui-pop-viewport-graph-disconnect = Déconnecter

egui-pop-viewport-graph-disconnected = { $from } déconnecté de { $to }

egui-pop-viewport-graph-duplicate = Dupliquer

egui-pop-viewport-graph-exists = le lien existe déjà

egui-pop-viewport-graph-expand = Déplier { $node }

egui-pop-viewport-graph-fold = Empiler { $group }

egui-pop-viewport-graph-label = Graphe de nœuds

egui-pop-viewport-graph-level-detail = détail

egui-pop-viewport-graph-level-overview = vue d’ensemble

egui-pop-viewport-graph-level-ports = ports

egui-pop-viewport-graph-minimap-label = Vue d’ensemble du graphe

egui-pop-viewport-graph-minimap-value = zoom { $zoom } %

egui-pop-viewport-graph-node-value = { $inputs } entrées, { $outputs } sorties, { $wires } liens

egui-pop-viewport-graph-port-input = { $node }, entrée { $port }

egui-pop-viewport-graph-port-output = { $node }, sortie { $port }

egui-pop-viewport-graph-port-value = { $type }, { $wires } liens

egui-pop-viewport-graph-refused = { $to } refuse { $from } : { $reason }

egui-pop-viewport-graph-role-input = port d’entrée

egui-pop-viewport-graph-role-node = nœud

egui-pop-viewport-graph-role-output = port de sortie

egui-pop-viewport-graph-role-stack = pile

egui-pop-viewport-graph-role-wire = lien

egui-pop-viewport-graph-same-node = un nœud ne peut pas s’alimenter lui-même

egui-pop-viewport-graph-same-side = deux entrées ou deux sorties

egui-pop-viewport-graph-select-destination = Sélectionner la destination

egui-pop-viewport-graph-select-source = Sélectionner la source

egui-pop-viewport-graph-types-differ = les types diffèrent ({ $from }, { $to })

egui-pop-viewport-graph-unfold = Déplier { $group } ({ $count } nœuds)

egui-pop-viewport-graph-value = { $nodes } nœuds, { $wires } liens, { $level }

egui-pop-viewport-graph-wire-hint = Clic : sélectionner le lien · Ctrl+clic : l’ajouter · Glisser : déplacer son extrémité la plus proche · Clic droit : son menu

egui-pop-viewport-graph-wire-input-picked = Lien depuis { $from } détaché de { $to } : choisissez une entrée

egui-pop-viewport-graph-wire-keys = Suppr pour déconnecter, Entrée pour déplacer son extrémité d’entrée, Maj+Entrée pour déplacer son extrémité de sortie

egui-pop-viewport-graph-wire-name = { $from } vers { $to }

egui-pop-viewport-graph-wire-output-picked = Lien vers { $to } détaché de { $from } : choisissez une sortie

egui-pop-viewport-graph-wire-started = Lien depuis { $port } : choisissez un port

egui-pop-viewport-graph-wire-tip = { $from_node } · { $from_port } vers { $to_node } · { $to_port }

egui-pop-viewport-graph-wires-selected = { $count } liens sélectionnés

egui-pop-viewport-histogram-clipped-highlights = hautes lumières écrêtées : { $percent } %

egui-pop-viewport-histogram-clipped-shadows = ombres écrêtées : { $percent } %

egui-pop-viewport-histogram-label = Histogramme

egui-pop-viewport-histogram-value = { $channels } ({ $bins } classes)

egui-pop-viewport-histogram-value-log = { $channels } ({ $bins } classes, logarithmique)

egui-pop-viewport-label = Visionneuse d’image

egui-pop-viewport-loupe-display = affichage

egui-pop-viewport-loupe-none = aucune valeur

egui-pop-viewport-loupe-scene = scène

egui-pop-viewport-navigator-label = Navigateur

egui-pop-viewport-navigator-value = zoom { $zoom } %, centre { $x }, { $y }

egui-pop-viewport-wheel-luminance = Luminance { $wheel }

egui-pop-viewport-wheel-value = teinte { $hue }°, chroma { $chroma } %, luminance { $luminance }

egui-pop-viewport-zoom-actual = 100 %

egui-pop-viewport-zoom-fit = Ajuster

egui-pop-viewport-zoom-frame-selection = Cadrer la sélection

egui-pop-viewport-zoom-in = Zoom avant

egui-pop-viewport-zoom-level = Niveau de zoom

egui-pop-viewport-zoom-out = Zoom arrière

egui-pop-views-add-filter = Ajouter un filtre

egui-pop-views-add-tag = Ajouter un mot-clé

egui-pop-views-blue = Bleu

egui-pop-views-clear-filters = Effacer la recherche
egui-pop-views-suggestions = Suggestions

egui-pop-views-collapse-stack = Replier la pile de { $count }

egui-pop-views-compare = Comparaison

egui-pop-views-compare-empty = Déposez des images ici pour les comparer

egui-pop-views-compare-full = La comparaison est pleine

egui-pop-views-compare-not-images = Ce ne sont pas des images à comparer

egui-pop-views-compare-remove = Retirer { $name } de la comparaison

egui-pop-views-empty = Vide

egui-pop-views-expand-stack = Déplier la pile de { $count }

egui-pop-views-failed = Chargement impossible : { $reason }

egui-pop-views-filmstrip = Bande de vignettes

egui-pop-views-filter-dates = Du { $from } au { $to }

egui-pop-views-filter-flag = Marque : { $flag }

egui-pop-views-filter-from = Depuis le { $from }

egui-pop-views-filter-label = Étiquette : { $label }

egui-pop-views-filter-rating = Note ≥ { $rating }

egui-pop-views-filter-tag = Mot-clé : { $tag }

egui-pop-views-filter-to = Jusqu’au { $to }

egui-pop-views-flag = Marque

egui-pop-views-green = Vert

egui-pop-views-item-move = Déplacer { $name }

egui-pop-views-label = Étiquette

egui-pop-views-label-toggle = Étiquette { $label }

egui-pop-views-library = Photothèque

egui-pop-views-list = Liste

egui-pop-views-loading = Chargement…

egui-pop-views-loading-image = Chargement de l’image { $number } sur { $total }

egui-pop-views-mark-best = Meilleure de la comparaison

egui-pop-views-mark-with-key = { $mark } ({ $key })

egui-pop-views-pick = Retenue

egui-pop-views-plot = Graphique

egui-pop-views-plot-bars = barres

egui-pop-views-plot-cursor = Curseur temporel

egui-pop-views-plot-line = ligne

egui-pop-views-plot-points = points

egui-pop-views-plot-series = { $name } ({ $kind }) : { $count } points, x de { $x_min } à { $x_max }, y de { $y_min } à { $y_max }

egui-pop-views-plot-series-empty = { $name } ({ $kind }) : aucun point

egui-pop-views-plot-steps = paliers

egui-pop-views-plot-time-cursor = Curseur temporel à { $time }

egui-pop-views-purple = Violet

egui-pop-views-rate-stars = Noter { $stars } sur 5

egui-pop-views-rating = Note

egui-pop-views-library-rated = Noté { $stars } sur 5

egui-pop-views-red = Rouge

egui-pop-views-reject = Rejetée

egui-pop-views-remove = Retirer { $item }

egui-pop-views-rename = Renommer { $name }

egui-pop-views-search = Rechercher

egui-pop-views-sort-ascending = Trier par ordre croissant

egui-pop-views-sort-clear = Non trié

egui-pop-views-sort-descending = Trier par ordre décroissant

egui-pop-views-sorted-down = { $column }, tri décroissant

egui-pop-views-sorted-up = { $column }, tri croissant

egui-pop-views-table = Tableau

egui-pop-views-transport-end = Aller à la fin

egui-pop-views-transport-keys = { $action } ({ $keys })

egui-pop-views-transport-loop = Boucle

egui-pop-views-transport-pause = Pause

egui-pop-views-transport-play = Lire

egui-pop-views-transport-play-backward = Lire à rebours

egui-pop-views-transport-start = Aller au début

egui-pop-views-transport-step-back = Reculer d’un pas

egui-pop-views-transport-step-forward = Avancer d’un pas

egui-pop-views-transport-stop = Arrêter

egui-pop-views-tree = Arborescence

egui-pop-views-tree-filter = Filtrer

egui-pop-views-tree-filter-announce = { $count } sur { $total } correspondent au filtre

egui-pop-views-tree-filter-count = { $count } sur { $total }

egui-pop-views-tree-filter-none = Aucune correspondance

egui-pop-views-unflagged = Sans marque

egui-pop-views-yellow = Jaune

egui-pop-window-exit-fullscreen = Quitter le plein écran (F11)

egui-pop-window-placed-by-system = Sous Wayland, le système place les fenêtres : leur taille est gardée, pas leur position

egui-pop-workbench-close-panel = Fermer { $panel }

egui-pop-workbench-zen-panel = Mode zen sur ce panneau

egui-pop-workbench-detach = Détacher dans une fenêtre

egui-pop-workbench-float = Faire flotter
egui-pop-workbench-float-refused = Faire flotter ({ $panel } ne peut pas flotter)
egui-pop-workbench-float-palettes-only = Faire flotter (seules les palettes flottent)
egui-pop-workbench-float-group = Faire flotter le groupe
egui-pop-workbench-dock-back = Réancrer

egui-pop-workbench-dock-in = Ancrer dans { $area }

egui-pop-workbench-dock-title = { $area } ({ $panels })

egui-pop-workbench-drop-here = Déposez un panneau ici

egui-pop-workbench-flyout-pin = Épingler { $panel }

egui-pop-workbench-fold = Replier { $area }


egui-pop-workbench-move-to = Déplacer vers { $area }


egui-pop-workbench-move-group = Déplacer le groupe

egui-pop-workbench-eject-group = Éjecter le groupe

egui-pop-workbench-nothing-to-open = Aucun panneau fermé ne peut s’ouvrir ici

egui-pop-workbench-move-window = Déplacer la fenêtre

egui-pop-workbench-new-instance = Nouveau : { $panel }
egui-pop-workbench-pick-title = Ouvrir un panneau
egui-pop-workbench-pick-hint = Tapez le nom d’un panneau

egui-pop-workbench-new-window = Nouvelle fenêtre

egui-pop-workbench-stays-docked = { $panel } ne peut pas aller dans une fenêtre

egui-pop-workbench-stays-out = { $panel } ne va pas dans { $area }

egui-pop-workbench-unfold = Déplier { $area }

egui-pop-workbench-window-title = { $panel } — { $application }

egui-pop-zen-hint = Mode zen : { $keys } pour quitter

egui-pop-zen-hint-no-key = Mode zen : le bord du haut montre la sortie

menu-app-menu-edit =
    .label = Édition

menu-app-menu-file =
    .label = Fichier

menu-app-menu-help =
    .label = Aide

menu-app-menu-view =
    .label = Affichage

panel-egui-pop-devtools =
    .title = Outils de développement

panel-egui-pop-history =
    .title = Historique

panel-egui-pop-jobs =
    .title = Tâches

plugin-egui-pop-admin =
    .title = Application des réglages

plugin-egui-pop-about =
    .title = À propos

plugin-egui-pop-agent-socket =
    .title = Socket des agents

plugin-egui-pop-arrangements =
    .title = Dispositions

plugin-egui-pop-clipboard =
    .title = Presse-papiers

plugin-egui-pop-contexts =
    .title = Pile de contextes

plugin-egui-pop-crash =
    .title = Rapports de plantage

plugin-egui-pop-devtools =
    .title = Développement

plugin-egui-pop-dialogs =
    .title = Dialogues

plugin-egui-pop-editors =
    .title = Éditeurs

plugin-egui-pop-files =
    .title = Fichiers

plugin-egui-pop-focus-mode =
    .title = Mode de focus

plugin-egui-pop-frame =
    .title = Cadre de la fenêtre

plugin-egui-pop-history =
    .title = Historique

plugin-egui-pop-i18n =
    .title = Langue

plugin-egui-pop-instance =
    .title = Instance unique

plugin-egui-pop-job-consoles =
    .title = Consoles des tâches

plugin-egui-pop-jobs =
    .title = Tâches

plugin-egui-pop-library =
    .title = Photothèque

plugin-egui-pop-links =
    .title = Liens

plugin-egui-pop-logs =
    .title = Journaux

plugin-egui-pop-notify =
    .title = Notifications

plugin-egui-pop-palette =
    .title = Palette de commandes

plugin-egui-pop-settings =
    .title = Réglages

plugin-egui-pop-strips =
    .title = Bandes

plugin-egui-pop-system-clipboard =
    .title = Presse-papiers du système

plugin-egui-pop-system-keys =
    .title = Raccourcis globaux

plugin-egui-pop-terminal =
    .title = Terminal

plugin-egui-pop-theme-editor =
    .title = Éditeur de thème

plugin-egui-pop-tips =
    .title = Astuces

plugin-egui-pop-toasts =
    .title = Notifications

plugin-egui-pop-tray =
    .title = Icône de la zone de notification

plugin-egui-pop-views =
    .title = Vues de données

plugin-egui-pop-window =
    .title = Fenêtre

setting-admin-window =
    .description = Ouvre les réglages dans une fenêtre à eux plutôt que par-dessus la fenêtre principale.
    .label = Réglages dans leur propre fenêtre

setting-appearance-accent-color =
    .description = Une couleur (#rrggbb) d’où l’accent est généré, en clair et en sombre : douze nuances dont le texte et le contraste se lisent dans le thème. Vide garde l’accent du thème.
    .label = Couleur d’accent

setting-appearance-focus =
    .label = Focus du clavier

setting-appearance-focus-choice-click = au clic

setting-appearance-focus-choice-hover = au survol

setting-appearance-focus-choice-system = comme le système

setting-appearance-font-mono =
    .description = Une famille dessinée en premier pour les nombres et le code, celles du thème derrière. Vide garde celles du thème.
    .label = Police à chasse fixe

setting-appearance-font-ui =
    .description = Une famille dessinée en premier pour le texte de l’interface, celles du thème derrière. Vide garde celles du thème.
    .label = Police de l’interface

setting-appearance-interface-zoom =
    .description = Agrandit ou réduit toute l’interface, dans chaque fenêtre (Ctrl+Alt+= et Ctrl+Alt+-).
    .label = Zoom de l’interface

setting-appearance-interface-zoom-choice-100- = 100 %

setting-appearance-interface-zoom-choice-110- = 110 %

setting-appearance-interface-zoom-choice-125- = 125 %

setting-appearance-interface-zoom-choice-150- = 150 %

setting-appearance-interface-zoom-choice-175- = 175 %

setting-appearance-interface-zoom-choice-200- = 200 %

setting-appearance-interface-zoom-choice-67- = 67 %

setting-appearance-interface-zoom-choice-75- = 75 %

setting-appearance-interface-zoom-choice-80- = 80 %

setting-appearance-interface-zoom-choice-90- = 90 %

setting-appearance-language =
    .description = La langue de l’interface ; Système suit celle du système.
    .label = Langue

setting-appearance-language-choice-system = Système

setting-appearance-scroll-bars =
    .description = Quand le contenu déborde : des barres telles que le thème les dessine (automatique), des barres pleines à côté du contenu (toujours), ou rien tant que le pointeur n’est pas dessus (au survol). Automatique donne aussi des barres pleines quand l’application signale que le système affiche toujours les siennes.
    .label = Barres de défilement

setting-appearance-scroll-bars-choice-always = toujours

setting-appearance-scroll-bars-choice-auto = automatique

setting-appearance-scroll-bars-choice-hover = au survol

setting-appearance-text-size =
    .description = Agrandit ou réduit le texte, sans les espacements (le zoom de l’interface agrandit tout). Rien n’a été lu du système : la valeur par défaut est 100 %.
    .label = Taille du texte

setting-appearance-text-size-choice-100- = 100 %

setting-appearance-text-size-choice-115- = 115 %

setting-appearance-text-size-choice-130- = 130 %

setting-appearance-text-size-choice-150- = 150 %

setting-appearance-text-size-choice-175- = 175 %

setting-appearance-text-size-choice-200- = 200 %

setting-appearance-text-size-choice-85- = 85 %

setting-appearance-theme-preference =
    .description = Quelle variante d’un thème qui en a une claire et une sombre est affichée : celle du système, ou toujours la claire ou la sombre. Un thème sans pendant garde la sienne.
    .label = Clair ou sombre

setting-appearance-theme-preference-choice-dark = sombre

setting-appearance-theme-preference-choice-light = clair

setting-appearance-theme-preference-choice-system = comme le système

setting-appearance-toast-corner =
    .description = Où s’affichent les notifications : dans un coin de la fenêtre, ou au milieu de son bord haut ou bas. La plus récente est la plus proche du bord.
    .label = Coin des notifications

setting-appearance-toast-corner-choice-bottom-center = en bas au centre

setting-appearance-toast-corner-choice-bottom-left = en bas à gauche

setting-appearance-toast-corner-choice-bottom-right = en bas à droite

setting-appearance-toast-corner-choice-top-center = en haut au centre

setting-appearance-toast-corner-choice-top-left = en haut à gauche

setting-appearance-toast-corner-choice-top-right = en haut à droite

setting-developer-agentSocket =
    .description = Permet à des programmes locaux de piloter cette application (en lecture seule, sauf si l’application autorise davantage).
    .label = Socket des agents

setting-developer-devtools =
    .description = Permet d’ouvrir le panneau des outils de développement (Affichage > Outils de développement) : résolutions des touches, journal, étapes, focus, échelle et chaque collecteur de débogage.
    .label = Outils de développement

setting-developer-log-level =
    .description = Ce que l’application écrit dans son fichier journal : des seules erreurs jusqu’au moindre détail.
    .label = Niveau de journalisation

setting-developer-log-level-choice-debug = débogage

setting-developer-log-level-choice-error = erreurs

setting-developer-log-level-choice-info = informations

setting-developer-log-level-choice-trace = traces

setting-developer-log-level-choice-warn = avertissements

setting-developer-show-keys =
    .description = Affiche la clé de traduction de chaque texte à la place du texte, pour trouver d’où il vient.
    .label = Afficher les clés de traduction

setting-dialogs-closable =
    .description = Un bouton de fermeture au bout de la ligne de titre de chaque dialogue, qui fait ce que fait Échap.
    .label = Bouton de fermeture sur chaque dialogue

setting-dialogs-movable =
    .description = Chaque dialogue a un bandeau de titre par lequel le faire glisser ; Alt+F7 le déplace avec les flèches.
    .label = Dialogues déplaçables

setting-files-native =
    .description = Choisir les fichiers avec le sélecteur du système quand il y en a un ; désactivé, avec celui d’egui-pop.
    .label = Utiliser le sélecteur de fichiers du système

setting-files-preview =
    .description = Le sélecteur de fichiers d’egui-pop montre l’aperçu et les informations du fichier sélectionné à côté de la liste ; Alt+P l’affiche ou le masque.
    .label = Aperçus dans le sélecteur de fichiers

setting-files-folders-first =
    .description = Le sélecteur de fichiers d’egui-pop liste les dossiers avant les fichiers dans tous les ordres ; désactivé, ils sont triés parmi les fichiers.
    .label = Dossiers d’abord dans le sélecteur de fichiers

setting-menus-icons =
    .description = Si les menus montrent les icônes des commandes dans une colonne à leur gauche (activé), aucune (désactivé), ou suivent le bureau (plateforme : désactivé sous GNOME, comme le dit KDE Plasma, activé ailleurs).
    .label = Icônes des menus

setting-menus-icons-choice-off = désactivé

setting-menus-icons-choice-on = activé

setting-menus-icons-choice-platform = plateforme

setting-notifications-desktop =
    .description = Où s’affichent les notifications : sur le bureau, sur le bureau seulement quand la fenêtre n’a pas le focus, ou dans la fenêtre.
    .label = Notifications du bureau

setting-notifications-desktop-choice-always = toujours

setting-notifications-desktop-choice-never = jamais

setting-notifications-desktop-choice-unfocused = hors focus

setting-palettes-fade-on-stroke =
    .description = Les palettes s’estompent pendant un tracé sur le canevas.
    .label = Estomper les palettes pendant le dessin

setting-palettes-idle-opacity =
    .description = L’opacité d’une palette quand le pointeur est ailleurs ; 1 la garde opaque.
    .label = Opacité des palettes loin du pointeur

setting-tips-dismissed =
    .description = Les astuces à ne plus afficher, par id ; vide pour toutes les afficher de nouveau.
    .label = Astuces écartées

setting-tips-off =
    .description = Les plugins dont les astuces sont désactivées, par id ; les autres affichent toujours les leurs.
    .label = Plugins sans astuces

setting-tips-seen =
    .description = Quand chaque astuce a été affichée pour la dernière fois, pour qu’elle ne revienne pas le même jour.
    .label = Astuces affichées

setting-tips-show =
    .description = L’astuce du jour et les conseils à côté de ce qu’ils concernent.
    .label = Afficher les astuces

setting-tips-used =
    .description = Les commandes déjà utilisées : leurs astuces ne s’affichent plus d’elles-mêmes.
    .label = Commandes utilisées

setting-window-bar-in-fullscreen =
    .description = Garde la barre de titre de l’application (ses boutons et ses éléments) en plein écran ; désactivé, le plein écran la masque.
    .label = Barre de titre en plein écran

setting-window-frame =
    .description = Qui dessine la barre de titre et les bords de la fenêtre : l’application (propre) ou le bureau (système).
    .label = Cadre de la fenêtre

setting-window-frame-choice-own = propre

setting-window-frame-choice-system = système

setting-workbench-float-move =
    .description = Ce que fait le déplacement d’une fenêtre flottante par sa barre de titre ou sa poignée : seulement la déplacer (déplacer), ou l’ancrer dans la zone où elle est lâchée, mise en évidence pendant le déplacement (ancrer ; là où le système cache la position des fenêtres, elle est seulement déplacée).
    .label = Déplacer une fenêtre

setting-workbench-float-move-choice-dock = ancrer

setting-workbench-float-move-choice-move = déplacer

setting-workbench-float-panels =
    .description = Quels panneaux peuvent flotter au-dessus de l’interface : tout panneau qui le permet (tous), ou seulement les palettes, les panneaux qui s’ouvrent flottants (palettes).
    .label = Panneaux flottants

setting-workbench-float-panels-choice-any = tous

setting-workbench-float-panels-choice-palettes = palettes

setting-workbench-group-drag-modifier =
    .description = La touche maintenue en faisant glisser un onglet pour déplacer tout son groupe d’onglets : shift, ctrl (cmd sur macOS) ou alt.
    .label = Touche de déplacement du groupe

setting-workbench-group-drag-modifier-choice-alt = alt

setting-workbench-group-drag-modifier-choice-ctrl = ctrl

setting-workbench-group-drag-modifier-choice-shift = shift

setting-workbench-group-handle-empty-space =
    .description = Si faire glisser la partie vide d’une barre d’onglets déplace tout son groupe d’onglets.
    .label = Déplacer un groupe par sa barre d’onglets

setting-workbench-group-handle-grip =
    .description = Si chaque barre d’onglets se termine par une poignée qui déplace tout son groupe d’onglets, même quand la barre est pleine.
    .label = Poignée de groupe

setting-workbench-group-handle-menu =
    .description = Si le menu d’un onglet propose de déplacer tout son groupe vers une autre zone ou une nouvelle fenêtre.
    .label = Déplacer le groupe dans le menu de l’onglet

setting-workbench-group-handle-modifier-drag =
    .description = Si un onglet glissé avec la touche de groupe maintenue (Touche de déplacement du groupe) emporte tout son groupe.
    .label = Déplacer un groupe avec une touche maintenue

setting-workbench-group-handle-move-window =
    .description = Si une fenêtre flottante affiche au bout de sa barre d’onglets une poignée qui déplace la fenêtre.
    .label = Poignée de déplacement de fenêtre

setting-workbench-panel-alignment =
    .description = Comment le panneau du bas s’aligne sur les barres latérales : toute la largeur (justifié), entre elles (centré), sous celle du début (début) ou sous celle de la fin (fin).
    .label = Alignement du panneau

setting-workbench-panel-alignment-choice-center = centré

setting-workbench-panel-alignment-choice-end = fin

setting-workbench-panel-alignment-choice-justify = justifié

setting-workbench-panel-alignment-choice-start = début

category-pointer = Pointeur

command-gesture-image-zoom =
    .description = Zoome l’image autour du pointeur, en marquant un arrêt à l’ajustement et à 100 %.
    .title = Image : zoomer au pointeur

command-gesture-image-zoom-free =
    .description = Zoome l’image autour du pointeur, sans arrêt.
    .title = Image : zoomer sans arrêt

command-gesture-image-pan =
    .description = Déplace l’image à la molette ou en la faisant glisser.
    .title = Image : déplacer

command-gesture-image-pan-x =
    .description = Déplace l’image latéralement à la molette.
    .title = Image : déplacer horizontalement

command-gesture-image-pan-y =
    .description = Déplace l’image vers le haut ou le bas à la molette.
    .title = Image : déplacer verticalement

command-gesture-image-zoom-cycle =
    .description = Passe à 100 %, puis 200 %, puis à l’ajustement, autour du pointeur.
    .title = Image : cycle de zoom

command-gesture-image-fit =
    .description = Ajuste toute l’image à la vue.
    .title = Image : ajuster

command-gesture-image-zoom-toggle =
    .description = Passe à 100 % autour du pointeur quand l’image est ajustée, sinon l’ajuste.
    .title = Image : ajuster ou 100 %

command-gesture-graph-zoom =
    .description = Zoome le graphe autour du pointeur.
    .title = Graphe de nœuds : zoomer au pointeur

command-gesture-graph-pan =
    .description = Déplace le graphe à la molette ou en le faisant glisser.
    .title = Graphe de nœuds : déplacer

command-gesture-graph-pan-x =
    .description = Déplace le graphe latéralement à la molette.
    .title = Graphe de nœuds : déplacer horizontalement

command-gesture-graph-pan-y =
    .description = Déplace le graphe vers le haut ou le bas à la molette.
    .title = Graphe de nœuds : déplacer verticalement

command-gesture-graph-fit =
    .description = Ajuste tout le graphe à la vue.
    .title = Graphe de nœuds : ajuster

command-gesture-value-step =
    .description = La molette avec ces touches fait avancer le curseur sous le pointeur, qu’il ait le focus ou non.
    .title = Valeurs : pas à la molette

command-gesture-value-fine =
    .description = Ces touches rendent le glissement, les flèches et la molette d’un curseur dix fois plus fins.
    .title = Valeurs : plus fin

command-gesture-sections-pull =
    .description = Un glissement sur une limite ou un titre avec ces touches déplace les sections du dessous d’un bloc, sans changer leurs hauteurs.
    .title = Sections : tirer d’un bloc

command-gesture-workbench-dock =
    .description = Maintenues pendant qu’on glisse une palette flottante, ces touches montrent où elle s’ancre ou rejoint une autre palette, et elle s’y ancre une fois lâchée ; avec le mode touche pour flotter, elles la gardent flottante.
    .title = Palettes : ancrer en glissant

command-gesture-value-coarse =
    .description = Ces touches rendent le glissement, les flèches et la molette d’un curseur dix fois plus grossiers.
    .title = Valeurs : plus grossier

command-gesture-value-panel =
    .description = La molette avec ces touches fait défiler le panneau, même au-dessus d’un curseur.
    .title = Valeurs : faire défiler le panneau

command-gesture-value-reset =
    .description = Un clic avec ces touches remet un curseur ou un bouton rotatif à sa valeur par défaut.
    .title = Valeurs : réinitialiser d’un clic

command-pointer-overrides =
    .description = Garde les gestes du pointeur que l’utilisateur a changés sur le profil en cours, ou les abandonne (`value` : keep ou drop).
    .title = Garder ou abandonner les gestes du pointeur changés

egui-pop-pointer-overrides-title = Profil de pointeur : { $profile }

egui-pop-pointer-overrides-detail = Vous avez changé { $count } gestes du pointeur. Les garder par-dessus ce profil, ou les abandonner ?

egui-pop-pointer-keep = Garder mes changements

egui-pop-pointer-drop = Abandonner mes changements

egui-pop-shortcuts-pointer-profile = Profil de pointeur : { $profile }

egui-pop-shortcuts-pointer-profile-changed = Profil de pointeur : { $profile } ({ $count } changés)

egui-pop-shortcuts-pointer-only = Gestes du pointeur seulement

egui-pop-shortcuts-pointer-add = Ajouter un geste

egui-pop-shortcuts-pointer-add-name = Ajouter un geste à { $command }

egui-pop-shortcuts-pointer-remove-name = Retirer { $keys } de { $command }

egui-pop-shortcuts-pointer-pad = Faites ici le geste pour { $command } : la molette, un pincement, un clic, un double clic ou un glissement, en tenant ses touches. Échap : annuler.

egui-pop-shortcuts-pointer-pad-name = Zone de geste

egui-pop-shortcuts-pointer-use = Utiliser { $keys }

egui-pop-shortcuts-pointer-alt = Alt avec un glissement ou la molette peut aller au gestionnaire de fenêtres sur certains bureaux Linux.

egui-pop-shortcuts-widget-uses = Gestes propres aux widgets

egui-pop-shortcuts-widget-uses-note = Ces widgets gardent ces gestes pour eux : les menus contextuels et le profil de pointeur les y laissent.

egui-pop-viewport-hint-zoom = zoomer

egui-pop-viewport-hint-zoom-free = zoomer sans arrêt

egui-pop-viewport-hint-pan = déplacer

egui-pop-viewport-hint-pan-x = déplacer latéralement

egui-pop-viewport-hint-pan-y = déplacer vers le haut ou le bas

egui-pop-viewport-hint-zoom-cycle = 100 %, 200 %, ajuster

egui-pop-viewport-hint-fit = ajuster

egui-pop-viewport-hint-zoom-toggle = ajuster ou 100 %

egui-pop-viewport-hint-leave = quitter

setting-input-pointer-profile =
    .description = Ce que font la molette, un pincement et les boutons de la souris sur l’image, le graphe de nœuds et les curseurs, comme dans darktable, Photoshop, Lightroom Classic, les outils de document (GIMP, Inkscape, le web), Blender et les éditeurs de nœuds, ou sur un pavé tactile. L’éditeur de raccourcis montre et change chaque geste.
    .label = Profil de pointeur

setting-input-pointer-profile-choice-document = document

setting-input-pointer-profile-choice-darktable = darktable

setting-input-pointer-profile-choice-photoshop = photoshop

setting-input-pointer-profile-choice-lightroom = lightroom

setting-input-pointer-profile-choice-blender = blender

setting-input-pointer-profile-choice-trackpad = pavé tactile

setting-input-slider-wheel =
    .description = Si la molette au-dessus d’un curseur fait défiler le panneau (protégée : le curseur n’avance qu’avec le focus ou les touches de pas) ou change la valeur (valeur) ; profil : comme le dit le profil de pointeur.
    .label = Molette sur les curseurs

setting-input-slider-wheel-choice-profile = profil

setting-input-slider-wheel-choice-guarded = protégée

setting-input-slider-wheel-choice-value = valeur

setting-input-dock-drag =
    .description = Un panneau flottant tiré par son titre : touche pour ancrer le déplace, et ne l’ancre qu’avec les touches d’ancrage tenues (Ctrl, ou Cmd sur macOS) ; touche pour flotter l’ancre, les touches le gardent flottant ; attente l’ancre après un arrêt sur une cible ; profil : comme le dit le profil de pointeur.
    .label = Glisser un panneau flottant

setting-input-dock-drag-choice-profile = profil

setting-input-dock-drag-choice-modifier-docks = touche pour ancrer

setting-input-dock-drag-choice-modifier-floats = touche pour flotter

setting-input-dock-drag-choice-dwell = attente

setting-input-image-double-click =
    .description = Ce que fait un double clic sur l’image : l’ajuster, quitter la vue (retour au navigateur, comme dans darktable) ou rien ; profil : comme le dit le profil de pointeur.
    .label = Double clic sur l’image

setting-input-image-double-click-choice-profile = profil

setting-input-image-double-click-choice-fit = ajuster

setting-input-image-double-click-choice-leave = quitter

setting-input-image-double-click-choice-nothing = rien

setting-input-wheel-device =
    .description = Ce qui envoie les événements de molette : auto distingue une molette de souris (lignes) d’un pavé tactile (points) ; certaines souris envoient aussi des points, et choisir souris ou pavé tactile tranche.
    .label = Appareil de la molette

setting-input-wheel-device-choice-auto = auto

setting-input-wheel-device-choice-mouse = souris

setting-input-wheel-device-choice-trackpad = pavé tactile

setting-input-wheel-speed =
    .description = La distance d’un cran de molette de souris, en défilement et sur les canevas, 1 étant la distance habituelle. Ce qu’envoie un pavé tactile reste tel quel.
    .label = Vitesse de la molette

setting-workbench-side-bar-position =
    .description = Où se trouve la barre latérale principale : à gauche, la secondaire à droite (gauche), ou l’inverse (droite).
    .label = Position de la barre latérale principale

setting-workbench-side-bar-position-choice-left = gauche

setting-workbench-side-bar-position-choice-right = droite

command-workbench-next-region =
    .description = Amène le clavier à la partie suivante de la fenêtre : la barre d’activité, une zone latérale ou du bas, le centre, une palette, le volet, la barre d’état.
    .title = Aller à la région suivante

command-workbench-previous-region =
    .description = Amène le clavier à la partie précédente de la fenêtre.
    .title = Aller à la région précédente

command-workbench-arrange-grid =
    .description = Dispose le groupe du panneau actif et les groupes voisins en lignes et en colonnes.
    .title = Disposer en grille

command-workbench-arrange-row =
    .description = Dispose le groupe du panneau actif et les groupes voisins côte à côte.
    .title = Disposer en ligne

command-workbench-arrange-column =
    .description = Dispose le groupe du panneau actif et les groupes voisins les uns au-dessus des autres.
    .title = Disposer en colonne

command-workbench-tab-next =
    .description = Affiche et active l’onglet suivant du groupe du panneau actif.
    .title = Aller à l’onglet suivant

command-workbench-tab-previous =
    .description = Affiche et active l’onglet précédent du groupe du panneau actif.
    .title = Aller à l’onglet précédent

command-workbench-toggle-primarySideBar =
    .description = Affiche ou masque la barre latérale principale : masquée, elle se replie sur sa bande et garde ses panneaux.
    .title = Afficher ou masquer la barre latérale principale

command-workbench-toggle-panel =
    .description = Affiche ou masque le panneau du bas : masqué, il garde ses panneaux.
    .title = Afficher ou masquer le panneau

command-workbench-toggle-secondarySideBar =
    .description = Affiche ou masque la barre latérale secondaire : masquée, elle se replie sur sa bande et garde ses panneaux.
    .title = Afficher ou masquer la barre latérale secondaire

command-workbench-layout-customize =
    .description = Ouvre le menu de la disposition : les zones, les agencements, l’enregistrement de l’agencement actuel, la place des barres latérales et du panneau.
    .title = Personnaliser la disposition…

command-workbench-layout-sideBarPosition =
    .description = Place la barre latérale principale à gauche ou à droite (`position` : `left` ou `right` ; sans elle, de l’autre côté).
    .title = Changer de côté la barre latérale principale

command-workbench-layout-panelAlignment =
    .description = Aligne le panneau du bas sous les éditeurs ou sur toute la largeur (`alignment` : `center`, `justify`, `start` ou `end` ; sans lui, passe de `center` à `justify` et inversement).
    .title = Panneau sur toute la largeur

menu-app-menu-layout =
    .label = Personnaliser la disposition

egui-pop-late-loading = Chargement de { $name }

egui-pop-late-retry = Réessayer { $name }

egui-pop-late-updating = Mise à jour de { $name }

egui-pop-layout-customize = Personnaliser la disposition

egui-pop-layout-with-key = { $action } ({ $keys })

egui-pop-layout-save-as = Enregistrer l’agencement actuel sous…

egui-pop-layout-side-bar-left = Barre latérale principale à gauche

egui-pop-layout-side-bar-right = Barre latérale principale à droite

egui-pop-layout-panel-center = Panneau sous les éditeurs

egui-pop-layout-panel-justify = Panneau sur toute la largeur

egui-pop-arrangement-save-title = Enregistrer l’agencement actuel

egui-pop-arrangement-save-verb = Enregistrer l’agencement

egui-pop-arrangement-name = Nom

egui-pop-arrangement-suggested = Agencement { $n }

category-video = Vidéo

category-viewer = Visionneuse

command-video-mute =
    .description = Coupe le son d’une vidéo (`muted` : true) ou le lui rend (false) ; sans `muted`, bascule.
    .title = Couper le son d’une vidéo

command-video-pause =
    .description = Met en pause une vidéo (`video`, son id).
    .title = Mettre une vidéo en pause

command-video-play =
    .description = Lit une vidéo (`video`, son id).
    .title = Lire une vidéo

command-video-seek =
    .description = Amène une vidéo (`video`) à une position (`seconds`), ou la déplace d’une durée (`by`, négative pour reculer), sans sortir de la vidéo.
    .title = Amener une vidéo à un instant

command-video-toggle =
    .description = Lit ou met en pause une vidéo (`video`, son id) ; depuis sa fin, la relit depuis le début.
    .title = Lire ou mettre en pause une vidéo

command-video-volume =
    .description = Règle le volume d’une vidéo (`volume`, de 0 à 1), ou le change (`by`) ; l’un comme l’autre lui rend le son.
    .title = Régler le volume d’une vidéo

command-viewer-back =
    .description = Affiche la page précédente de la visionneuse.
    .title = Précédente

command-viewer-copy-link =
    .description = Copie l’adresse de la page de la visionneuse.
    .title = Copier le lien de la page

command-viewer-find =
    .description = Ouvre la recherche de la visionneuse ; avec `query`, cherche dans la page et va à la première correspondance.
    .title = Rechercher dans la page

command-viewer-find-next =
    .description = Va à la correspondance suivante de la recherche de la visionneuse.
    .title = Correspondance suivante dans la page

command-viewer-find-previous =
    .description = Va à la correspondance précédente de la recherche de la visionneuse.
    .title = Correspondance précédente dans la page

command-viewer-forward =
    .description = Affiche la page suivante de la visionneuse, après un retour.
    .title = Suivante

command-viewer-load-images =
    .description = Charge les images d’un hôte (`host`) que montre la page de la visionneuse, et retient l’hôte ; le choix de l’utilisateur seul.
    .title = Charger les images d’un hôte

command-viewer-open-outside =
    .description = Ouvre la page de la visionneuse hors de l’application (la copie en ligne d’une page `docs:`), par le service des liens ; la demande d’un agent est confirmée par l’utilisateur.
    .title = Ouvrir la page à l’extérieur

command-viewer-reload =
    .description = Charge à nouveau la page de la visionneuse.
    .title = Recharger la page

command-viewer-state =
    .description = La page de la visionneuse (adresse, état ou erreur, titre, titres de sections, texte, liens, ce que son HTML n’a pas montré), son historique, sa recherche, son zoom, ses images et les hôtes autorisés.
    .title = Lire la visionneuse

command-viewer-video-ahead =
    .description = Avance la vidéo de la visionneuse de quelques secondes.
    .title = Avancer la vidéo

command-viewer-video-back =
    .description = Recule la vidéo de la visionneuse de quelques secondes.
    .title = Reculer la vidéo

command-viewer-video-louder =
    .description = Monte le volume de la vidéo de la visionneuse d’un cran.
    .title = Monter le son de la vidéo

command-viewer-video-quieter =
    .description = Baisse le volume de la vidéo de la visionneuse d’un cran.
    .title = Baisser le son de la vidéo

command-viewer-video-seek =
    .description = Amène la vidéo de la visionneuse à une position (`seconds`).
    .title = Amener la vidéo à un instant

command-viewer-video-toggle =
    .description = Lit ou met en pause la vidéo de la visionneuse ; depuis sa fin, la relit depuis le début.
    .title = Lire ou mettre en pause la vidéo

command-viewer-video-volume =
    .description = Règle le volume de la vidéo de la visionneuse (`volume`, de 0 à 1).
    .title = Régler le volume de la vidéo

command-viewer-zoom-in =
    .description = Agrandit la page de la visionneuse d’un cran.
    .title = Agrandir la page

command-viewer-zoom-out =
    .description = Réduit la page de la visionneuse d’un cran.
    .title = Réduire la page

command-viewer-zoom-reset =
    .description = Rend à la page de la visionneuse sa taille normale.
    .title = Taille normale de la page

egui-pop-views-video-no-player = Cette application n'a pas de lecteur vidéo

egui-pop-views-viewer-address = Adresse

egui-pop-views-viewer-back = Précédente

egui-pop-views-viewer-code-block = Bloc de code

egui-pop-views-viewer-embed-own-window = Cette vidéo est lue dans sa propre fenêtre

egui-pop-views-viewer-embed-show = Afficher la vidéo

egui-pop-views-viewer-embed-too-small = Le panneau est trop petit pour le lecteur de YouTube

egui-pop-views-viewer-embed-too-small-detail = Le lecteur de YouTube demande au moins { $min } sur { $min } pixels ; il aurait ici { $width } sur { $height }. Agrandissez le panneau ou ouvrez la vidéo à l’extérieur.

egui-pop-views-viewer-empty = Rien n’est ouvert. Les pages d’aide et les images s’ouvrent ici.

egui-pop-views-viewer-find = Rechercher dans la page

egui-pop-views-viewer-find-close = Fermer la recherche

egui-pop-views-viewer-find-count = { $at } sur { $count }

egui-pop-views-viewer-find-next = Correspondance suivante

egui-pop-views-viewer-find-none = Aucune correspondance

egui-pop-views-viewer-find-previous = Correspondance précédente

egui-pop-views-viewer-forward = Suivante

# The bar over an HTML page: what it holds that the viewer does not show.
egui-pop-views-viewer-simplified = Non affiché ici : { $what }. Ouvrir à l’extérieur montre la page entière.

egui-pop-views-viewer-image-missing = Image non affichée : { $alt }

egui-pop-views-viewer-images-blocked = Les images de { $host } ne sont pas chargées.

egui-pop-views-viewer-images-load = Charger les images de { $host }

egui-pop-views-viewer-loading = Chargement de { $target }…

egui-pop-views-viewer-no-connection = Cette page n’a pas pu être chargée

egui-pop-views-viewer-not-found = Cette page n’existe pas

egui-pop-views-viewer-page = Page

egui-pop-views-viewer-reload = Recharger

egui-pop-views-viewer-too-large = Cette page est trop grande pour être affichée ici

egui-pop-views-viewer-unsupported = Cette page ne peut pas être affichée ici

egui-pop-views-viewer-video-failed = Cette vidéo ne peut pas être lue ici

egui-pop-views-viewer-video-loading = Ouverture de la vidéo…

egui-pop-views-viewer-video-pause = Pause

egui-pop-views-viewer-video-picture = Vidéo : { $name }

egui-pop-views-viewer-video-play = Lecture

egui-pop-views-viewer-video-position = Position

egui-pop-views-viewer-video-time = { $elapsed } / { $total }

egui-pop-views-viewer-video-volume = Volume

egui-pop-views-viewer-zoom = Zoom de la page : { $zoom }

egui-pop-views-viewer-zoom-in = Agrandir

egui-pop-views-viewer-zoom-out = Réduire

panel-egui-pop-viewer =
    .title = Visionneuse

plugin-egui-pop-video =
    .title = Vidéo

plugin-egui-pop-viewer =
    .title = Visionneuse

setting-viewer-image-hosts =
    .description = Les hôtes dont la visionneuse charge les images, chacun autorisé par vous une fois ; vide pour être de nouveau consulté.
    .label = Images chargées depuis

category-timeline = Ligne de temps

command-timeline-add-clip =
    .description = Ajoute un clip à la piste `track` (son id) d’une ligne de temps, commençant à `seconds` ou `time` (sinon à la tête de lecture), long de `length` secondes, lisant sa source à partir de `offset` secondes ; `label`, `source` (ce qu’il lit, pour l’application), `source_length` (le découpage s’arrête aux bouts de la source) et `color` (`#rrggbb`) sont facultatifs. Refusé là où il chevaucherait un clip. Répond son id dans `added`. Un pas de l’historique.
    .title = Ajouter un clip à une ligne de temps

command-timeline-add-marker =
    .description = Ajoute un repère à une ligne de temps à `seconds` ou `time` (sinon à la tête de lecture), nommé `label`, de type (`kind`) `marker` ou `cue`, de couleur `color` (`#rrggbb`, sinon celle du thème). Répond son id dans `added`. Un pas de l’historique.
    .title = Ajouter un repère à une ligne de temps

command-timeline-move-clip =
    .description = Déplace le clip `id` d’une ligne de temps pour qu’il commence à `seconds` ou `time`, et sur la piste `track` (son id) ; ce qui n’est pas donné reste. Refusé là où il chevaucherait un clip ou sortirait des bornes. Un pas de l’historique.
    .title = Déplacer un clip sur une ligne de temps

command-timeline-pause =
    .description = Demande à une ligne de temps de se mettre en pause.
    .title = Mettre une ligne de temps en pause

command-timeline-play =
    .description = Demande à une ligne de temps de lire à la vitesse `speed` (1 par défaut, négative à rebours) ; l’application fait avancer le temps.
    .title = Lire une ligne de temps

command-timeline-remove-clip =
    .description = Retire le clip `id` d’une ligne de temps, ou les clips `ids` (un seul pas de l’historique pour tous).
    .title = Retirer des clips d’une ligne de temps

command-timeline-remove-marker =
    .description = Retire le repère `id` d’une ligne de temps. Un pas de l’historique.
    .title = Retirer un repère d’une ligne de temps

command-timeline-ripple-delete =
    .description = Retire le clip `id` d’une ligne de temps, ou les clips `ids`, et referme les trous qu’ils laissent : les clips qui les suivent sur leurs pistes reculent. Un seul pas de l’historique.
    .title = Supprimer des clips en refermant le trou

command-timeline-select-clips =
    .description = Sélectionne les clips `ids` d’une ligne de temps (une liste vide les relâche) ; les touches agissent sur le dernier. Pas un pas de l’historique.
    .title = Sélectionner des clips sur une ligne de temps

command-timeline-set-range =
    .description = Règle la plage d’une ligne de temps de `start` à `end` (en secondes), ou l’efface (`clear` : true) ; `loop` dit si la lecture y tourne en boucle. Un pas de l’historique.
    .title = Régler la plage d’une ligne de temps

command-timeline-set-time =
    .description = Amène la tête de lecture d’une ligne de temps (`timeline`, son id) à `seconds`, à `time` (un texte dans l’échelle de la ligne : `1:02.5`, `00:01:02:12`, `17.2.480`), ou la déplace de `by` secondes ; sans sortir de ses bornes.
    .title = Déplacer la tête de lecture d’une ligne de temps

command-timeline-split-clip =
    .description = Coupe en deux le clip `id` d’une ligne de temps, ou les clips `ids`, à `seconds` ou à `time` (sinon à la tête de lecture) : chacun s’y arrête et un nouveau clip y commence, qui lit la suite de sa source. Refusé si le temps n’est pas dans chacun, à une image au moins de ses bouts. Répond les ids des nouveaux clips dans `added`. Un seul pas de l’historique.
    .title = Couper des clips sur une ligne de temps

command-timeline-trim-clip =
    .description = Amène le début du clip `id` d’une ligne de temps à `start` et sa fin à `end` (en secondes sur la ligne de temps ; l’un, l’autre ou les deux). Son décalage dans sa source suit son début ; il s’arrête aux bouts de sa source, à ses voisins et aux bornes. Un pas de l’historique chacun.
    .title = Découper un clip sur une ligne de temps

command-timeline-go-to-end =
    .description = Place la tête de lecture d’une ligne de temps à la fin de ses bornes, comme Fin.
    .title = Aller à la fin d’une ligne de temps

command-timeline-go-to-start =
    .description = Place la tête de lecture d’une ligne de temps au début de ses bornes, comme Début.
    .title = Aller au début d’une ligne de temps

command-timeline-shuttle-backward =
    .description = Demande à une ligne de temps de lire à rebours à 1, ou deux fois plus vite quand elle le fait déjà, comme J.
    .title = Faire défiler une ligne de temps à rebours

command-timeline-shuttle-forward =
    .description = Demande à une ligne de temps de lire en avant à 1, ou deux fois plus vite quand elle le fait déjà (jusqu’à 32×), comme L.
    .title = Faire défiler une ligne de temps en avant

command-timeline-step-backward =
    .description = Recule la tête de lecture d’une ligne de temps d’une unité, ou du grand pas de Maj avec `big`, et met en pause, comme Gauche.
    .title = Reculer une ligne de temps d’un pas

command-timeline-step-forward =
    .description = Avance la tête de lecture d’une ligne de temps d’une unité (une image, un temps, une seconde), ou du grand pas de Maj avec `big`, et met en pause, comme Droite.
    .title = Avancer une ligne de temps d’un pas

command-timeline-toggle-loop =
    .description = Active ou coupe la lecture en boucle d’une ligne de temps sur sa plage, comme Ctrl+L. Un pas de l’historique.
    .title = Boucler ou non la plage d’une ligne de temps

command-timeline-toggle-play =
    .description = Demande à une ligne de temps de lire en avant à 1, ou de se mettre en pause quand elle lit, comme Espace.
    .title = Lire ou mettre en pause une ligne de temps

egui-pop-views-text-log = Journal

egui-pop-views-text-log-body = Message

egui-pop-views-text-log-collapse = Afficher la première ligne

egui-pop-views-text-log-count = { $count } lignes sur { $total }

egui-pop-views-text-log-entity = Entité

egui-pop-views-text-log-expand = Afficher les { $count } lignes

egui-pop-views-text-log-filter = Filtrer

egui-pop-views-text-log-follow = Suivre

egui-pop-views-text-log-level = Niveau

egui-pop-views-text-log-more = +{ $count } lignes

egui-pop-views-text-log-show-level = Afficher les lignes { $level }

egui-pop-views-text-log-time = Temps

egui-pop-views-timeline = Ligne de temps

egui-pop-views-timeline-add-clip = Ajouter un clip

egui-pop-views-timeline-add-marker = Ajouter un repère

egui-pop-views-timeline-clear-range = Effacer la plage

egui-pop-views-timeline-clip = Clip { $label } sur { $track }, de { $start } à { $end }

egui-pop-views-timeline-cue = Cue { $label } à { $time }

egui-pop-views-timeline-loop-off = Ne plus boucler

egui-pop-views-timeline-loop-on = Boucler sur la plage

egui-pop-views-timeline-marker = Repère { $label } à { $time }

egui-pop-views-timeline-move-marker = Déplacer le repère

egui-pop-views-timeline-move-clip = Déplacer le clip

egui-pop-views-timeline-move-clips = Déplacer les clips

egui-pop-views-timeline-new-marker = Repère { $number }

egui-pop-views-timeline-remove-clip = Retirer le clip

egui-pop-views-timeline-remove-clips = Retirer les clips

egui-pop-views-timeline-remove-marker = Retirer le repère

egui-pop-views-timeline-ripple-delete = Supprimer et refermer

egui-pop-views-timeline-set-range = Régler la plage

egui-pop-views-timeline-speed = { $speed }×

egui-pop-views-timeline-split-clip = Couper le clip

egui-pop-views-timeline-split-clips = Couper les clips

egui-pop-views-timeline-trim-clip = Découper le clip

plugin-egui-pop-timeline =
    .title = Ligne de temps

egui-pop-viewport-nav-hand = Main : glisser pour déplacer (H pour quitter)

egui-pop-viewport-nav-hand-button = Main

egui-pop-viewport-nav-hint = Glisser du bouton du milieu, Espace+glisser ou H pour déplacer · Ctrl+molette pour zoomer · F pour cadrer

command-view-fit =
    .description = Cadre tout le contenu du canevas en cours.
    .title = Ajuster la vue

command-view-frame-selection =
    .description = Cadre la sélection du canevas en cours (tout son contenu quand rien n’est sélectionné).
    .title = Cadrer la sélection

command-view-hand =
    .description = Active ou désactive le mode main : un glisser du bouton principal déplace les canevas (pour un stylet, un écran tactile ou une souris sans bouton du milieu). Espace maintenu fait de même un instant.
    .title = Mode main

command-view-pan-down =
    .description = Déplace la vue du canevas en cours vers le bas.
    .title = Déplacer vers le bas

command-view-pan-left =
    .description = Déplace la vue du canevas en cours vers la gauche.
    .title = Déplacer vers la gauche

command-view-pan-right =
    .description = Déplace la vue du canevas en cours vers la droite.
    .title = Déplacer vers la droite

command-view-pan-up =
    .description = Déplace la vue du canevas en cours vers le haut.
    .title = Déplacer vers le haut

command-view-zoom-100 =
    .description = Affiche le canevas en cours à 100 % (une unité, ou un pixel, par point).
    .title = Zoom à 100 %

command-view-zoom-in =
    .description = Agrandit le canevas en cours, autour de son centre.
    .title = Zoom avant

command-view-zoom-out =
    .description = Réduit le canevas en cours, autour de son centre.
    .title = Zoom arrière

command-pop-agent-confirm =
    .description = La réponse de l’utilisateur à la demande d’un agent : être appairé (`id`) ou exécuter un appel destructif (`run`).
    .title = Répondre à la demande d’un agent

command-pop-agent-grant =
    .description = Fixe l’accès d’un agent appairé (`agent`), ou celui d’un défaut (`default` : unpaired ou paired) : un préréglage (`preset` : read-only, editor ou full), les données privées montrées ou retenues (`private` : lieux, personnes, chemins de fichiers), ou les deux. Réservé à l’utilisateur.
    .title = Fixer l’accès d’un agent

command-pop-agent-list =
    .description = Les agents appairés (connectés maintenant, vus pour la dernière fois) et les défauts, avec ce que chacun peut faire.
    .title = Lister les agents appairés

command-pop-agent-revoke =
    .description = Révoque un appairage (`agent`) : son jeton n’appaire plus et ses connexions ouvertes se ferment. Réservé à l’utilisateur.
    .title = Révoquer l’appairage d’un agent

command-settings-export =
    .description = Écrit dans un fichier les réglages que vous avez modifiés ; les secrets sont laissés de côté.
    .title = Exporter les réglages
command-settings-import =
    .description = Lit un fichier de réglages : ce qu'il changerait, puis les changements choisis, en une seule étape d'annulation.
    .title = Importer des réglages
command-settings-importPreview =
    .title = Aperçu d'un import de réglages
command-settings-undoImport =
    .title = Annuler le dernier import de réglages

menu-workbench-panel-windows =
    .label = Déplacer vers la fenêtre
menu-workbench-panel-group-windows =
    .label = Déplacer le groupe vers la fenêtre
menu-workbench-panel-groups =
    .label = Déplacer vers le groupe
menu-workbench-group-open =
    .label = Ouvrir un panneau
command-workbench-panel-open =
    .description = Ouvre `panel` par `pop.panel.open` : là où il était quand il a été fermé (`place` : `last`, par défaut ; cette place disparue, dans le groupe d’onglets du panneau actif si ses zones l’y autorisent, sinon dans sa propre zone), `here` (le groupe d’onglets qui contient `group`, sinon celui du panneau actif) ou dans une zone (`center`, `start_side`, `end_side`, `bottom`). Pour un panneau déclaré en plusieurs instances, `instance` : `new` ouvre une nouvelle instance (son id dans `instance`), l’id d’une instance ouvre celle-là.
    .title = Ouvrir un panneau
command-workbench-panel-pick =
    .description = Liste tous les panneaux dans la palette de commandes ; celui choisi s’ouvre là où il était quand il a été fermé (`workbench.panel.open`, `place` : `last`).
    .title = Ouvrir un panneau…
command-workbench-panel-move =
    .description = Ancre le panneau actif, ou `panel`, dans une zone (`area` : `center`, `start_side`, `end_side` ou `bottom`).
    .title = Déplacer le panneau vers une zone
command-workbench-panel-float =
    .description = Fait flotter le panneau actif, ou `panel`, au-dessus de l’interface, là où est sa zone ; avec `group`, tout son groupe d’onglets ancré, en un seul groupe d’onglets flottant (Réancrer le remet en place).
    .title = Faire flotter le panneau
command-workbench-panel-detach =
    .description = Déplace le panneau actif, ou `panel`, dans une fenêtre à lui ; avec `group`, son groupe d’onglets entier.
    .title = Détacher le panneau dans une fenêtre
command-workbench-panel-move-to-group =
    .description = Ancre le panneau actif, ou `panel`, dans le groupe d’onglets qui contient `group`, après ses onglets : sorti d’où il était, flottant, détaché ou ancré.
    .title = Déplacer le panneau vers un groupe
command-workbench-panel-dock-back =
    .description = Ancre de nouveau le panneau actif, ou `panel`, flottant ou détaché, là d’où il est parti (sinon dans sa propre zone).
    .title = Réancrer le panneau
command-workbench-panel-close =
    .description = Ferme le panneau actif, ou `panel`.
    .title = Fermer le panneau
