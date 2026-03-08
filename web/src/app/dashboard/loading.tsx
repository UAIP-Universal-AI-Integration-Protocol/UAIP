import { Loader2 } from "lucide-react"

export default function DashboardLoading() {
    return (
        <div className="flex flex-col items-center justify-center p-8 text-center text-muted-foreground min-h-[50vh] bg-background/50 h-full w-full">
            <Loader2 className="mb-4 h-8 w-8 animate-spin text-primary opacity-80" />
            <h3 className="text-xl font-medium text-foreground mb-1">Loading Application Data</h3>
            <p className="text-sm">Please wait while we initialize your workspace...</p>
        </div>
    )
}
