"use client";

import Link from "next/link";
import { ArrowRight, Cable, ChartNoAxesCombined, LockKeyhole, RadioTower, ServerCog, Workflow, ExternalLink } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { motion, Variants } from "framer-motion";
import { SiteHeader } from "@/components/site-header";
import { SiteFooter } from "@/components/site-footer";

const metrics = [
  { value: "229+", label: "Passing tests" },
  { value: "6", label: "Protocol adapters" },
  { value: "TLS 1.3", label: "Secure transport" },
  { value: "<50ms", label: "Fast local routing" }
];

const features = [
  {
    icon: LockKeyhole,
    title: "Security by default",
    description: "JWT, mTLS, role-based access control, and encrypted payloads for enterprise environments."
  },
  {
    icon: Cable,
    title: "Protocol interoperability",
    description: "HTTP, WebSocket, MQTT, NATS, OPC UA, Modbus, and WebRTC in one platform."
  },
  {
    icon: Workflow,
    title: "Automation engine",
    description: "Rule, workflow, and scenario orchestration for multi-device and AI-driven operations."
  },
  {
    icon: RadioTower,
    title: "Real-time operations",
    description: "WebSocket channels and stream adapters for low-latency commands and telemetry."
  },
  {
    icon: ServerCog,
    title: "Production architecture",
    description: "Rust services with observability, health probes, and horizontal deployment strategy."
  },
  {
    icon: ChartNoAxesCombined,
    title: "Built-in visibility",
    description: "Metrics endpoints and Grafana dashboards make system behavior easy to inspect."
  }
];

const protocols = ["HTTP/REST", "WebSocket", "MQTT", "NATS", "OPC UA", "Modbus TCP", "WebRTC"];

const containerVariants: Variants = {
  hidden: { opacity: 0 },
  visible: {
    opacity: 1,
    transition: {
      staggerChildren: 0.1,
    },
  },
};

const itemVariants: Variants = {
  hidden: { opacity: 0, y: 20 },
  visible: { opacity: 1, y: 0, transition: { duration: 0.5, ease: "easeOut" } },
};

export default function HomePage() {
  return (
    <div className="relative flex min-h-screen flex-col">
      <SiteHeader />
      <main className="flex-1 space-y-32 pb-16 overflow-hidden">
        {/* Hero Section */}
        <section className="relative flex flex-col items-center justify-center min-h-[85vh] text-center px-4 sm:px-6">
          {/* Abstract Background Elements */}
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[800px] h-[500px] bg-cyan-500/20 blur-[120px] rounded-full pointer-events-none" />
          <div className="absolute top-1/4 right-1/4 w-[400px] h-[400px] bg-orange-500/20 blur-[100px] rounded-full pointer-events-none" />

          <motion.div
            className="relative z-10 max-w-5xl space-y-8 flex flex-col items-center"
            variants={containerVariants}
            initial="hidden"
            animate="visible"
          >
            <motion.div variants={itemVariants}>
              <Badge variant="secondary" className="px-4 py-1.5 rounded-full border-cyan-500/30 bg-cyan-500/10 text-cyan-400 backdrop-blur-md">
                <span className="flex h-2 w-2 rounded-full bg-cyan-400 mr-2 animate-pulse" />
                Enterprise AI + IoT Platform
              </Badge>
            </motion.div>

            <motion.h1
              variants={itemVariants}
              className="text-balance text-5xl font-extrabold tracking-tight sm:text-7xl bg-clip-text text-transparent bg-gradient-to-br from-foreground via-foreground/90 to-muted-foreground pb-2"
            >
              Connect AI agents and industrial devices in one secure control plane.
            </motion.h1>

            <motion.p
              variants={itemVariants}
              className="max-w-2xl text-xl text-muted-foreground/90 leading-relaxed"
            >
              UAIP Hub unifies authentication, device routing, protocol adapters, and observability so teams can ship production-grade automation faster.
            </motion.p>

            <motion.div variants={itemVariants} className="flex flex-wrap items-center justify-center gap-4 pt-4">
              <Button asChild size="lg" className="h-14 px-8 text-base rounded-full bg-primary hover:bg-primary/90 text-primary-foreground shadow-[0_0_40px_-10px_rgba(6,182,212,0.5)] transition-all hover:scale-105">
                <Link href="/docs/getting-started" target="_blank" rel="noopener noreferrer">
                  Start building free <ArrowRight className="ml-2 h-5 w-5" />
                </Link>
              </Button>
              <Button asChild size="lg" variant="secondary" className="h-14 px-8 text-base rounded-full border-white/10 bg-white/5 hover:bg-white/10 backdrop-blur-md transition-all hover:scale-105">
                <Link href="/dashboard" target="_blank" rel="noopener noreferrer">
                  Explore Dashboard <ExternalLink className="ml-2 h-4 w-4" />
                </Link>
              </Button>
            </motion.div>
          </motion.div>
        </section>

        {/* Metrics Section */}
        <section className="relative z-10 mx-auto max-w-7xl px-6">
          <motion.div
            className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
            initial="hidden"
            whileInView="visible"
            viewport={{ once: true, margin: "-100px" }}
            variants={containerVariants}
          >
            {metrics.map((metric) => (
              <motion.div
                key={metric.label}
                variants={itemVariants}
                whileHover={{ y: -5, transition: { duration: 0.2 } }}
                className="relative overflow-hidden group rounded-xl border border-white/10 bg-white/5 backdrop-blur-xl p-6 shadow-2xl transition-all hover:border-white/20 hover:bg-white/10"
              >
                <div className="absolute inset-0 bg-gradient-to-br from-white/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity" />
                <p className="text-4xl font-bold bg-clip-text text-transparent bg-gradient-to-r from-cyan-400 to-blue-500 mb-2">
                  {metric.value}
                </p>
                <p className="text-sm font-medium text-muted-foreground uppercase tracking-wider">
                  {metric.label}
                </p>
              </motion.div>
            ))}
          </motion.div>
        </section>

        {/* Features Section */}
        <section className="mx-auto max-w-7xl px-6 space-y-12">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            transition={{ duration: 0.5 }}
            className="text-center space-y-4"
          >
            <p className="font-mono text-sm uppercase tracking-[0.2em] text-cyan-500 font-semibold">Core capabilities</p>
            <h2 className="text-4xl sm:text-5xl font-bold tracking-tight">Designed for distributed AI operations</h2>
          </motion.div>

          <div className="grid gap-6 md:grid-cols-2 xl:grid-cols-3">
            {features.map((feature, i) => (
              <motion.div
                key={feature.title}
                initial={{ opacity: 0, y: 20 }}
                whileInView={{ opacity: 1, y: 0 }}
                viewport={{ once: true, margin: "-50px" }}
                transition={{ duration: 0.5, delay: i * 0.1 }}
              >
                <Card className="h-full border-white/10 bg-gradient-to-b from-white/5 to-transparent backdrop-blur-md hover:bg-white/10 transition-all duration-300 group overflow-hidden relative">
                  <div className="absolute -inset-x-0 bottom-0 h-px bg-gradient-to-r from-transparent via-cyan-500/50 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-500" />
                  <CardHeader className="space-y-4">
                    <div className="w-12 h-12 rounded-xl bg-gradient-to-br from-cyan-500/20 to-blue-500/20 flex items-center justify-center border border-cyan-500/20 group-hover:scale-110 transition-transform duration-300">
                      <feature.icon className="h-6 w-6 text-cyan-400" />
                    </div>
                    <div>
                      <CardTitle className="text-xl mb-2">{feature.title}</CardTitle>
                      <CardDescription className="text-base text-muted-foreground/80 leading-relaxed">
                        {feature.description}
                      </CardDescription>
                    </div>
                  </CardHeader>
                </Card>
              </motion.div>
            ))}
          </div>
        </section>

        {/* Protocols Section */}
        <section className="mx-auto max-w-7xl px-6">
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            whileInView={{ opacity: 1, scale: 1 }}
            viewport={{ once: true }}
            transition={{ duration: 0.5 }}
            className="rounded-3xl border border-white/10 bg-gradient-to-br from-white/5 to-white/0 backdrop-blur-xl p-10 sm:p-14 relative overflow-hidden"
          >
            <div className="absolute top-0 right-0 w-96 h-96 bg-orange-500/10 blur-[100px] rounded-full pointer-events-none" />

            <div className="relative z-10 flex flex-col md:flex-row gap-10 items-center justify-between">
              <div className="space-y-4 flex-1">
                <p className="font-mono text-sm uppercase tracking-[0.2em] text-orange-500 font-semibold">Adapters</p>
                <h2 className="text-3xl sm:text-4xl font-bold">Protocol coverage out of the box</h2>
                <p className="text-muted-foreground/80 text-lg max-w-xl">
                  Seamlessly interact with diverse industrial and modern device ecosystems using our pre-built, high-performance adapters.
                </p>
              </div>
              <div className="flex-1 flex flex-wrap gap-3 justify-center md:justify-end">
                {protocols.map((protocol, i) => (
                  <motion.div
                    key={protocol}
                    initial={{ opacity: 0, x: 20 }}
                    whileInView={{ opacity: 1, x: 0 }}
                    viewport={{ once: true }}
                    transition={{ duration: 0.3, delay: i * 0.1 }}
                  >
                    <Badge variant="secondary" className="px-4 py-2 text-sm bg-white/10 hover:bg-white/20 transition-colors border-white/5">
                      {protocol}
                    </Badge>
                  </motion.div>
                ))}
              </div>
            </div>
          </motion.div>
        </section>

        {/* CTA Section */}
        <section className="mx-auto max-w-5xl px-6">
          <motion.div
            initial={{ opacity: 0, y: 30 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            transition={{ duration: 0.5 }}
            className="rounded-[2.5rem] border border-cyan-500/30 bg-gradient-to-br from-cyan-950/50 to-blue-950/50 p-10 sm:p-16 text-center relative overflow-hidden flex flex-col items-center shadow-2xl"
          >
            {/* subtle noise texture */}

            <div className="relative z-10 space-y-6 flex flex-col items-center">
              <h2 className="text-4xl sm:text-5xl font-bold text-white">Build quickly. Operate safely.</h2>
              <p className="max-w-2xl text-xl text-cyan-100/70">
                Use the docs to launch local infrastructure, authenticate agents, register devices, and run end-to-end scenarios with observable metrics.
              </p>
              <div className="pt-4">
                <Button asChild size="lg" className="h-14 px-8 text-base rounded-full bg-cyan-500 hover:bg-cyan-400 text-cyan-950 font-bold shadow-[0_0_30px_-5px_rgba(6,182,212,0.5)] transition-all hover:scale-105">
                  <Link href="/docs/getting-started" target="_blank" rel="noopener noreferrer">
                    Launch with quick start <ExternalLink className="ml-2 h-5 w-5" />
                  </Link>
                </Button>
              </div>
            </div>
          </motion.div>
        </section>
      </main>
      <SiteFooter />
    </div>
  );
}
