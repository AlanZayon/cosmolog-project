import { Suspense } from "react";
import CreateLoreEntryPage from "@/page-components/CreateLoreEntryPage";

export default function Page() {
  return (
    <Suspense fallback={null}>
      <CreateLoreEntryPage />
    </Suspense>
  );
}
