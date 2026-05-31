# Bloomberg-style Quant Terminal Platform

## AI-Assisted Quant Trading Backend + Research SDK + AI Agent Platform Core

**Modular architecture for institutional-grade quantitative trading.**

```
┌─────────────────────────────────────────────────────┐
│                  AI AGENT PLATFORM                    │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────────┐  │
│  │ Research │ │ Strategy  │ │   Risk Manager      │  │
│  │   SDK    │ │  Engine   │ │   Agent (RMA)       │  │
│  └──────────┘ └──────────┘ └──────────────────────┘  │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────────┐  │
│  │  Signal  │ │ Portfolio│ │   Journal Agent      │  │
│  │  Agent   │ │  Agent   │ │   (JRNL)             │  │
│  └──────────┘ └──────────┘ └──────────────────────┘  │
├─────────────────────────────────────────────────────┤
│                   BACKEND SERVICES                    │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────────┐  │
│  │  Market  │ │ Execution│ │   Telegram Bridge    │  │
│  │  Data    │ │  Engine  │ │   (Alert Service)    │  │
│  └──────────┘ └──────────┘ └──────────────────────┘  │
├─────────────────────────────────────────────────────┤
│                   CORE LAYER                          │
│  ┌──────────┐ ┌──────────┐ ┌──────────────────────┐  │
│  │  Types   │ │ Database │ │   Config/Security    │  │
│  └──────────┘ └──────────┘ └──────────────────────┘  │
└─────────────────────────────────────────────────────┘
```
