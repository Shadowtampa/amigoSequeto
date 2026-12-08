# 4. Sorteio em ciclo único, sem fallback

Data: 2026-12-08. Status: aceito.

## Decisão
- O sorteio forma um único ciclo com todos os participantes (A → B → … → A).
- Pessoas do mesmo Grupo não podem ser vizinhas no ciclo (na direção de quem tira).
- Algoritmo: embaralhar e tentar montar o ciclo com backtracking; se não existir ciclo válido, recusar com mensagem que cita o grupo problemático.
- Sem fallback para pares fechados.

## Consequências
- Condição necessária: nenhum grupo pode ter mais da metade dos participantes.
- O algoritmo é a parte com mais regra: desenvolvido com testes primeiro.
