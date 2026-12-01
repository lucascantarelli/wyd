---
name: revisar-observabilidade
description: Revisa logs, métricas, traces, alertas, dashboards e sinais de saúde do WYD, com foco em diagnóstico, custo e ausência de segredo. Use ao instrumentar serviço, revisar incidente, propor alerta ou avaliar se o deploy pode ser observado.
---

# Revisar observabilidade

Observabilidade é a capacidade de responder "o que quebrou, onde e para quem" sem adivinhar. Sinal que
ninguém usa é custo.

## Quando usar

- Serviço/rota nova, incidente, alerta barulhento ou dashboard vazio.
- PR que toca log, métrica, health/ready ou notificação.
- Antes de deploy que precisa de rollback observável.

## Quando não usar

- Correção de bug sem sinal novo.
- Monitoramento de produção real sem acesso autorizado.

## Passos

1. Liste as perguntas operacionais: está up? está rápido? está correto? quem é afetado?
2. Para cada uma, aponte o sinal que responde (log, métrica, trace, health) e onde ele vive.
3. Confira log estruturado, nível, correlação e ausência de segredo/PII; erro sem contexto não ajuda.
4. Confira métricas de tráfego, erro e duração (ou as do domínio) e cardinalidade aceitável.
5. Avalie alerta: sintoma, limiar, janela, ação e dono; alerta sem ação vira ruído.
6. Verifique health/ready, timeout, retry e o que o rollback observa.
7. Entregue lacunas, custo e o teste/simulação que prova o sinal.

## Como verificar

| Alegação | Prova |
|---|---|
| o sinal existe | amostra de log/métrica/trace ou endpoint |
| o alerta dispara | teste/simulação ou regra com limiar e janela |
| não há segredo | busca no log/amostra; valor nunca citado |
| o dashboard responde à pergunta | painel e consulta nomeados |
| o rollback é observável | health/ready e métrica antes/depois |

## Quando parar e perguntar

- O sinal exige serviço, conta ou retenção que você não controla.
- O limiar depende de baseline de produção.
- O alerta exige decisão de plantão/escalada.

## Armadilhas

- Logar tudo e não conseguir achar nada.
- Alerta em causa interna em vez de sintoma.
- Métrica com ID de jogador/sessão e cardinalidade explosiva.
- Dashboard que ninguém olha.
- Declarar "monitorado" sem amostra do sinal.
