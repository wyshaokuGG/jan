import { DownloadManagement } from '@/containers/DownloadManegement'
import { StatusItems } from '@/containers/extensions/StatusItems'
import { NavCoworkTools } from './NavCoworkTools'
import { NavHistory } from './NavHistory'
import { NavMain } from './NavMain'
import { NavProjects } from './NavProjects'
import { useLeftPanel } from '@/hooks/useLeftPanel'
import { useEffect, useRef } from 'react'
import { useLocation } from '@tanstack/react-router'

import {
  Sidebar,
  SidebarContent,
  SidebarTrigger,
  SidebarHeader,
  SidebarRail,
  useSidebar,
} from '@/components/ui/sidebar'
import { cn } from '@/lib/utils'
import { useTitlebarLayout } from '@/stores/titlebar-layout-store'
import { useState } from 'react'
import { GalaxyLicenseDialog } from '@/containers/dialogs/GalaxyLicenseDialog'
import { useLicenseStore } from '@/hooks/useLicense'

export function LeftSidebar() {
  const [licenseDialogOpen, setLicenseDialogOpen] = useState(false)
  const isLicensed = useLicenseStore((state) => state.activated)
  const { open: isLeftPanelOpen } = useLeftPanel()
  // Right-align the header and hide "Jan" when native controls own the top-left
  // (macOS, or a Linux DE placing buttons left).
  const leftButtons = useTitlebarLayout((s) => s.layout.left.length)
  const reserveLeft = IS_MACOS || leftButtons > 0
  const { isMobile, closeMobileForNavigation } = useSidebar()
  // The mobile overlay is modal: leave it when a navigation lands on a new page
  // (dialogs opened from its rows keep it open underneath).
  const pathname = useLocation({ select: (location) => location.pathname })
  const lastPathname = useRef(pathname)
  useEffect(() => {
    if (lastPathname.current !== pathname) {
      lastPathname.current = pathname
      closeMobileForNavigation()
    }
  }, [pathname, closeMobileForNavigation])
  return (
    <div className='relative z-50'>
      <Sidebar variant="floating" collapsible="offcanvas">
        <SidebarHeader className="flex px-1">
          <div className={cn("flex items-center w-full justify-between", reserveLeft && "justify-end")}>
            {!reserveLeft && (
              <button
                type="button"
                className="ml-2 flex items-baseline gap-1 font-medium font-studio"
                aria-label="Jan Galaxy license"
                onClick={() => setLicenseDialogOpen(true)}
              >
                <span>Jan</span>
                <span className="text-[10px] font-normal text-muted-foreground">
                  galaxy
                </span>
              </button>
            )}
            <div className="flex items-center">
              {/* On mobile the page header already hosts the download indicator. */}
              {isLeftPanelOpen && !isMobile && <DownloadManagement />}
              <SidebarTrigger className="text-muted-foreground rounded-full hover:bg-sidebar-foreground/8! -mt-0.5 relative z-50 ml-0.5" />
            </div>
          </div>
          <NavMain
            afterSearch={
              isLicensed ? <NavCoworkTools section="artifacts" /> : undefined
            }
            beforeSettings={isLicensed ? <NavCoworkTools /> : undefined}
          />
        </SidebarHeader>
        <SidebarContent className="mask-b-from-95% mask-t-from-98%">
          <NavProjects />
          <NavHistory />
        </SidebarContent>
        <StatusItems />
        {!isMobile && <SidebarRail />}
      </Sidebar>
      <GalaxyLicenseDialog
        open={licenseDialogOpen}
        onOpenChange={setLicenseDialogOpen}
      />
    </div>
  )
}
