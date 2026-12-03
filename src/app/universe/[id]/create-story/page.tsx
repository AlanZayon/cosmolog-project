import { Suspense } from "react";
import CreateStoryPage from "@/page-components/CreateStoryPage";

export default function Page() {
  return (
    <Suspense fallback={null}>
      <CreateStoryPage />
    </Suspense>
  );
}
