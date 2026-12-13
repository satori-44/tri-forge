#pragma once

#include "CoreMinimal.h"
#include "Engine/PrimaryDataAsset.h"
#include "TriForgeAsset.generated.h"

/**
 * Unreal asset wrapper for a TRI-FORGE compiled package.
 *
 * This is metadata scaffolding only: the .tsp binary format and package importer are not
 * implemented yet. Do not populate these fields as if they were validated package data.
 */
UCLASS(BlueprintType)
class TRIFORGERUNTIME_API UTriForgeAsset : public UPrimaryDataAsset
{
    GENERATED_BODY()

public:
    /** Version of the eventual TRI-FORGE package format. Zero means unspecified. */
    UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "TRI-FORGE")
    int32 PackageFormatVersion = 0;

    /** Estimated triangles represented by the compiled package. */
    UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "TRI-FORGE", meta = (ClampMin = "0"))
    int64 TriangleCount = 0;

    /** Uncompressed payload size in bytes when populated by a future importer. */
    UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "TRI-FORGE", meta = (ClampMin = "0"))
    int64 UncompressedPayloadBytes = 0;

    /** Source asset path for provenance and re-build workflows. */
    UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "TRI-FORGE")
    FSoftObjectPath SourceAsset;
};
