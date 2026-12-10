# ji

## Descriptions des commits par rôle

`ji commit` demande toujours un titre et une description générale (« Pourquoi »).
Le titre se saisit directement. Pour « Pourquoi » et les champs facultatifs
« Quoi », « Comment » et « Contexte », appuyez sur `e` pour ouvrir l'éditeur,
puis sur Entrée pour valider ; Entrée ou Échap permet de passer un champ
facultatif. L'éditeur est choisi via `VISUAL`, puis `EDITOR` (sinon `nano`).
Il est possible d'ajouter des descriptions facultatives pour différents rôles :

```sh
ji commit --role-description "dev=Validation des sessions ajoutée" \
          --role-description "designer=Formulaire de connexion mis à jour"
```

Le nom du rôle est libre et sensible à la casse. Une même commande ne peut
donner qu'une description par rôle. Les descriptions sont enregistrées et
signées avec le commit.

```sh
ji log                 # description générale
ji log --role designer # description designer si disponible, sinon générale
ji log --role dev      # description dev si disponible, sinon générale
```

Le rôle ne filtre ni ne modifie l'historique. Les anciens commits conservent
leur description générale.
