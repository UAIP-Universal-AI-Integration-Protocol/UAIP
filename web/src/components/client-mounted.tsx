"use client"

import { useEffect, useState } from "react"

type ClientMountedProps = {
    children: React.ReactNode
    fallback?: React.ReactNode
    className?: string
}

export function ClientMounted({ children, fallback = null, className }: ClientMountedProps) {
    const [mounted, setMounted] = useState(false)

    useEffect(() => {
        setMounted(true)
    }, [])

    if (!mounted) {
        return (
            <div className={className} suppressHydrationWarning>
                {fallback}
            </div>
        )
    }

    return <>{children}</>
}
