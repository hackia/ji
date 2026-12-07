# ji

## Descriptions des commits par rôle

`ji commit` demande toujours un titre et une description générale (« Pourquoi »).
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
