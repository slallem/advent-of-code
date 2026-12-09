
# 2026-12-09
# Généré depuis Claude avec le prompt suivant:
# "A l'instar de 2018/day01, crée moi le solveur python pour le day02 en suivant le format deja utilisé pour day01"
# Je constate que:
# - la philosophie de mon code a été respectée (langage, langue des variables et des commentaires)
# - le contexte et les consignes de l'exercice ont été déduites sans rien me demander (je n'ai pas précisé qu'il s'agissait d'Advent-of-code 2018 !!)

from collections import Counter

f = open('input.txt', 'r')
lines = [row.strip() for row in f.readlines() if row.strip()]

# Part 1 : checksum = (ids avec une lettre exactement 2 fois) * (ids avec une lettre exactement 3 fois)
twos = 0
threes = 0
for row in lines:
    counts = Counter(row).values()
    if 2 in counts:
        twos += 1
    if 3 in counts:
        threes += 1
print("part 1 : {} * {} = {}".format(twos, threes, twos * threes))

# Part 2 : deux ids qui different d'un seul caractere (meme position), on affiche les lettres communes
nbval = len(lines)
for i in range(0, nbval):
    for j in range(i + 1, nbval):
        a, b = lines[i], lines[j]
        diff = [k for k in range(len(a)) if a[k] != b[k]]
        if len(diff) == 1:
            common = a[:diff[0]] + a[diff[0] + 1:]
            print("part 2 : {} et {} -> {}".format(a, b, common))
            exit(0)
