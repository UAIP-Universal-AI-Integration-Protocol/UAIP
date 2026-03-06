import type { Metadata } from "next";

import { AppSidebar, MobileSidebar } from "@/components/app-sidebar";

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
    <div className="flex h-full min-h-screen">
      <div className="hidden h-full md:flex md:w-72 md:flex-col md:fixed md:inset-y-0 z-[80]">
        <AppSidebar />
      </div>
      <main className="md:pl-72 flex-1 h-full">
        <div className="flex items-center p-4 md:hidden border-b mb-4">
          <MobileSidebar />
          <span className="font-bold ml-2">UAIP Hub</span>
        </div>
        {children}
      </main>
    </div>
  );
}
