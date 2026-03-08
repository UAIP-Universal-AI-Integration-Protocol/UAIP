import type { Metadata } from "next";

import { AppSidebar, MobileSidebar } from "@/components/app-sidebar";
import { ClientMounted } from "@/components/client-mounted";

export const metadata: Metadata = {
  title: "UAIP Hub",
  description: "Universal AI Integration Protocol Hub Interface",
};

export default function DashboardLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <ClientMounted
      className="flex h-full min-h-screen"
      fallback={
        <div className="flex min-h-screen items-center justify-center bg-background/50 text-sm text-muted-foreground">
          Initializing dashboard...
        </div>
      }
    >
      <div className="flex h-full min-h-screen">
        <div className="hidden h-full md:fixed md:inset-y-0 md:flex md:w-72 md:flex-col z-[80]">
          <AppSidebar />
        </div>
        <main className="md:pl-72 flex-1 h-full">
          <div className="mb-4 flex items-center border-b p-4 md:hidden">
            <MobileSidebar />
            <span className="ml-2 font-bold">UAIP Hub</span>
          </div>
          {children}
        </main>
      </div>
    </ClientMounted>
  );
}
