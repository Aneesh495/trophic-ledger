use tl_spatial::GridCellSummary;
use tl_types::LedgerResult;

/// Exports aggregated grid cells as RFC 7946 GeoJSON Polygon squares.
/// Raw coordinates of sensitive taxa are never present because `GridCellSummary` operates
/// exclusively on generalized cell centroids and grid resolutions.
pub fn export_grid_geojson(cells: &[GridCellSummary]) -> LedgerResult<String> {
    let features: Vec<serde_json::Value> = cells
        .iter()
        .map(|cell| {
            let half = (cell.resolution_deg * 0.5).max(0.05);
            let lon0 = (cell.center_lon - half).clamp(-180.0, 180.0);
            let lon1 = (cell.center_lon + half).clamp(-180.0, 180.0);
            let lat0 = (cell.center_lat - half).clamp(-90.0, 90.0);
            let lat1 = (cell.center_lat + half).clamp(-90.0, 90.0);
            serde_json::json!({
                "type": "Feature",
                "id": cell.grid_id,
                "properties": {
                    "grid_id": cell.grid_id,
                    "resolution_deg": cell.resolution_deg,
                    "cell_area_km2": cell.cell_area_km2,
                    "dominant_biome": cell.dominant_biome,
                    "observation_count": cell.observation_count,
                    "distinct_taxa_count": cell.distinct_taxa_count,
                    "total_effort_hours": cell.total_effort_hours,
                    "contains_sensitive_taxa": cell.contains_sensitive_taxa,
                },
                "geometry": {
                    "type": "Polygon",
                    "coordinates": [[
                        [lon0, lat0],
                        [lon1, lat0],
                        [lon1, lat1],
                        [lon0, lat1],
                        [lon0, lat0]
                    ]]
                }
            })
        })
        .collect();

    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "name": "trophic_ledger_sampling_effort_grid",
        "features": features,
    });
    Ok(serde_json::to_string_pretty(&fc)?)
}
