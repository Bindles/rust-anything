<!-- i18n: source=698390e4 status=draft -->

# À lire d’abord

<div class="lede">

Rust est un langage qui repère des familles entières de bogues avant même que votre programme ne se
lance. Ce livre vous enseigne la partie de Rust dont vous avez besoin pour écrire de vrais
programmes, dans un français simple, une idée à la fois.

</div>

## À qui s’adresse ce livre

Ce livre s’adresse à deux types de lecteurs.

- **Vous débutez en programmation.** Rien ici ne suppose que vous ayez déjà écrit du code. Chaque
  mot nouveau est expliqué la première fois qu’il apparaît, et un glossaire se trouve à la fin du
  livre.
- **Vous savez déjà programmer dans un autre langage.** Vous irez plus vite. Repérez les encadrés
  intitulés *Vous venez d’un autre langage ?* Ils comparent Rust à Python, JavaScript, Java et C ou
  C++.

Nous nous arrêtons avant les sujets avancés. Vous ne rencontrerez ni code `unsafe`, ni programmation
asynchrone, ni macros que vous écrivez vous-même, ni fils d’exécution (threads), ni les règles
complètes des durées de vie (lifetimes). Ces sujets sont réels et utiles, mais ils deviennent plus
faciles quand les bases vous semblent naturelles. L’[annexe D](a4-next-steps.md) les présente comme
vos prochaines étapes.

Quand vous aurez terminé, vous saurez lire la plupart du code Rust pour débutants, écrire de petits
programmes en ligne de commande et comprendre les messages d’erreur du compilateur. Cette dernière
compétence est la plus importante. En Rust, le compilateur est un professeur strict, et vous
passerez beaucoup de temps à discuter avec lui.

## Pourquoi apprendre Rust ?

La plupart des programmes sont écrits dans un langage qui vérifie très peu de choses avant leur
exécution. Vous découvrez les erreurs plus tard, quand un utilisateur les trouve. Rust vérifie
davantage en amont. Il refuse de compiler un programme qui pourrait lire de la mémoire libérée, ou
modifier une valeur pendant que quelqu’un d’autre la lit. Les premières semaines en sont plus
difficiles, et les années suivantes plus sereines.

Un exemple récent vient d’Anthropic. Son équipe d’ingénierie a fait passer l’API Messages, le
service qui se trouve derrière Claude, de Python à Rust. L’équipe indique que la version Rust
consomme environ 70 % de CPU en moins par requête et plus de 80 % de mémoire en moins par requête,
et que le temps médian avant le premier jeton a baissé d’environ 20 % (Figure 1). L’article mérite
d’être lu en entier : [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Figure 1. Résultats annoncés pour le passage d’Anthropic de Python à Rust. Les lignes ont été mesurées sur des périodes différentes et à des endroits différents ; lisez-les comme trois résultats séparés, et non comme un score unique." />
<figcaption aria-hidden="true"><strong>Figure 1.</strong> Résultats annoncés pour le passage
d’Anthropic de Python à Rust. Les lignes ont été mesurées sur des périodes différentes et à des
endroits différents ; lisez-les comme trois résultats séparés, et non comme un score
unique.</figcaption>
</figure>

Prenez cette histoire avec prudence. Elle décrit un très grand service, écrit et vérifié par une
grande équipe, et cette équipe dit que le plus difficile n’a pas été d’écrire le Rust. Le plus
difficile a été de prouver que le nouveau code se comportait exactement comme l’ancien. Pour la
plupart des lecteurs de ce livre, la vitesse n’est pas la principale raison d’apprendre Rust. Les
raisons principales sont plus simples :

- **Moins de surprises.** Des familles entières de bogues ne peuvent pas se produire en Rust sûr
  (safe Rust).
- **De bons messages d’erreur.** Le compilateur vous dit ce qui ne va pas, et souvent comment le
  corriger.
- **Un seul outil pour tout.** `cargo` compile, exécute, teste et gère les bibliothèques.
- **Il fonctionne partout.** Outils en ligne de commande, serveurs web, jeux, téléphones et
  navigateur.

Il est aussi honnête de dire que Rust est plus difficile à apprendre que Python ou JavaScript. Les
recherches sur les personnes qui apprennent Rust, dont une étude portant sur plus de 60 000 lecteurs
du livre officiel de Rust, montrent que beaucoup s’arrêtent ou peinent sur la possession (ownership)
et l’emprunt (borrowing), le sujet de la partie II. Ce livre y met donc le plus de soin.

## Comment ce livre enseigne

Nous n’avons pas deviné une méthode d’enseignement. Nous avons lu ce que la recherche dit de ce qui
marche pour les débutants, et nous l’avons appliqué. En voici la version courte. La liste complète,
avec les sources et notre degré de certitude pour chaque point, se trouve à
l’[annexe E](a5-about.md).

1.  **Devinez avant de regarder.** Vous prédisez ce que fait un programme, puis vous l’exécutez.
    Même une mauvaise supposition aide à retenir la bonne réponse. Les pédagogues appellent cela
    *Prédire, Exécuter, Investiguer, Modifier, Créer* (PRIMM, de l’anglais *Predict, Run,
    Investigate, Modify, Make*).
2.  **Étudiez des exemples résolus, puis l’aide s’efface.** Les débutants apprennent plus avec un
    exemple terminé dont chaque étape est commentée qu’avec une page blanche. À mesure que vous
    progressez, les exemples raccourcissent et les exercices s’allongent.
3.  **Testez-vous, et revenez aux idées anciennes.** Se rappeler quelque chose de mémoire apprend
    plus que le relire. Chaque série de questions mêle des idées nouvelles et des idées anciennes.
4.  **Dessinez la machine.** Beaucoup d’erreurs viennent d’une mauvaise image de ce que fait
    l’ordinateur. Nous dessinons la mémoire dès le début, et nous réutilisons les mêmes images.
5.  **Traitez les erreurs comme de l’information.** Vous verrez de vraies erreurs du compilateur,
    copiées telles quelles, avec chaque partie expliquée.

Chaque idée suit les mêmes six étapes (Figure 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Figure 2. La boucle utilisée dans chaque section. Les étapes 1 et 5 vous demandent de vous rappeler ou de deviner avant de voir la réponse. C’est voulu." />
<figcaption aria-hidden="true"><strong>Figure 2.</strong> La boucle utilisée dans chaque section.
Les étapes 1 et 5 vous demandent de vous rappeler ou de deviner avant de voir la réponse. C’est
voulu.</figcaption>
</figure>

## Comment lire un chapitre

Chaque chapitre commence par une courte liste de ce que vous allez apprendre. Ensuite, les encadrés
vous disent quoi faire.

| Encadré                             | Ce qu’il vous demande                                                                        |
|-------------------------------------|----------------------------------------------------------------------------------------------|
| **Prédisez d’abord**                | Arrêtez-vous. Dites ou écrivez ce que vous pensez qu’il va se passer. Puis continuez à lire. |
| **Essayez**                         | Modifiez l’exemple et relancez-le. Le casser est permis.                                     |
| **Créez-le**                        | Écrivez un petit programme à partir d’un fichier vide. Des indices sont fournis.             |
| **Testez-vous**                     | Répondez de mémoire. Les réponses sont à la fin du livre.                                    |
| **Attention**                       | Une erreur que beaucoup d’apprenants font.                                                   |
| **Vous venez d’un autre langage ?** | Une comparaison pour les lecteurs qui savent déjà programmer.                                |
| **En résumé**                       | Une courte liste à retenir, et souvent une image.                                            |

Certains chapitres ont aussi un encadré *Remettez les lignes dans l’ordre* : un court programme dont
les lignes sont mélangées. Vous retrouvez l’ordre. Il n’y a ni piège ni ligne en trop.

Ne sautez pas les encadrés. Lire seulement paraît facile et apprend peu. Les encadrés paraissent
plus durs, et c’est là que vous apprenez.

## Lancer les exemples

Chaque exemple de code de ce livre a été compilé et exécuté avec un vrai compilateur Rust (version
1.97, édition 2024) avant d’être imprimé. Si un exemple montre une sortie, c’est celle que le
programme a produite. S’il montre une erreur, c’est celle qu’a affichée le compilateur.

Vous pouvez copier n’importe quel exemple avec la souris, mais ce n’est pas obligatoire. Dans
l’édition web, chaque bloc de code a un bouton Copier. Le dossier `code/` placé à côté de ce livre
contient chaque programme sous forme de fichier, que vous pouvez ouvrir dans votre éditeur.

Les commandes du terminal sont présentées seules, sans `$` devant, pour que vous puissiez les coller
directement dans un terminal. Leur sortie se trouve dans un encadré séparé, en dessous.

**Terminal**

``` bash
rustc --version
```

**Sortie**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Votre numéro de version sera différent, et ce n’est pas grave. Toute version à partir de la 1.85
convient à ce livre.

## Le parcours

Le livre compte treize chapitres répartis en quatre parties (Figure 3). Vous pouvez déjà écrire des
programmes utiles après le [chapitre 7](07-enums-and-match.md). Les [chapitres 8](08-collections.md)
à [13](13-project-wordfreq.md) transforment ces idées en vrais outils, et le
[chapitre 13](13-project-wordfreq.md) en construit un du début à la fin.

<figure>
<img src="figures/book-map.svg"
alt="Figure 3. Le parcours à travers ce livre. Les chapitres 4 et 5 sont ceux à prendre lentement." />
<figcaption aria-hidden="true"><strong>Figure 3.</strong> Le parcours à travers ce livre. Les
chapitres 4 et 5 sont ceux à prendre lentement.</figcaption>
</figure>

> **Astuce.**
>
> Prévoyez une courte séance chaque jour plutôt qu’une longue séance par semaine. Le rappel en
> mémoire fonctionne mieux quand vous laissez passer un peu de temps entre deux essais. Vingt à
> quarante minutes par jour suffisent.

Quand tout est en place, tournez la page et installez Rust.
