use super::{
    AZIMUTH, Color, EId, ELEVATION, Kind, LIGHT_X, LIGHT_Y, LIGHT_Z, LightSource,
    convert_light_source, convert_lighting_child, with_fixture,
};

#[test]
fn unsupported_lighting_tag_returns_transparent_flood_with_diffuse_control() -> Result<(), String> {
    with_fixture(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><filter><feDiffuseLighting id="target"><feDistantLight azimuth="30" elevation="40"/></feDiffuseLighting></filter></svg>"#,
        |node, _, _| {
            match convert_lighting_child(node, EId::FeFlood, &[]) {
                Kind::Flood(flood) => {
                    assert_eq!(flood.color, Color::black());
                    assert_eq!(flood.opacity.get(), 0.0);
                }
                _ => {
                    return Err(
                        "unsupported lighting did not produce a transparent flood".to_owned()
                    );
                }
            }
            assert!(matches!(
                convert_lighting_child(node, EId::FeDiffuseLighting, &[]),
                Kind::DiffuseLighting(_)
            ));
            Ok(())
        },
    )
}

fn light_source(
    children: &str,
    check: impl FnOnce(Option<LightSource>) -> Result<(), String>,
) -> Result<(), String> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg"><filter><feDiffuseLighting id="target">{children}</feDiffuseLighting></filter></svg>"#
    );
    with_fixture(&source, |node, _, _| check(convert_light_source(node)))
}

fn assert_point(light: Option<LightSource>) -> Result<(), String> {
    let Some(LightSource::PointLight(point)) = light else {
        return Err("expected point light".to_owned());
    };
    assert_eq!((point.x, point.y, point.z), (LIGHT_X, LIGHT_Y, LIGHT_Z));
    Ok(())
}

fn assert_distant(light: Option<LightSource>) -> Result<(), String> {
    let Some(LightSource::DistantLight(distant)) = light else {
        return Err("expected distant light".to_owned());
    };
    assert_eq!((distant.azimuth, distant.elevation), (AZIMUTH, ELEVATION));
    Ok(())
}

#[test]
fn light_sources_preserve_authored_attributes() -> Result<(), String> {
    light_source(
        r#"<feDistantLight azimuth="30" elevation="40"/>"#,
        assert_distant,
    )?;
    light_source(r#"<fePointLight x="2" y="3" z="4"/>"#, assert_point)?;
    light_source(
        r#"<feSpotLight x="2" y="3" z="4" pointsAtX="2" pointsAtY="3" pointsAtZ="4" specularExponent="2" limitingConeAngle="30"/>"#,
        |light| {
            let Some(LightSource::SpotLight(spot)) = light else {
                return Err("expected spot light".to_owned());
            };
            assert_eq!((spot.x, spot.y, spot.z), (LIGHT_X, LIGHT_Y, LIGHT_Z));
            assert_eq!(
                (spot.points_at_x, spot.points_at_y, spot.points_at_z),
                (LIGHT_X, LIGHT_Y, LIGHT_Z)
            );
            assert_eq!(spot.specular_exponent.get(), LIGHT_X);
            assert_eq!(spot.limiting_cone_angle, Some(AZIMUTH));
            Ok(())
        },
    )
}

#[test]
fn first_supported_light_wins_and_unsupported_children_are_skipped() -> Result<(), String> {
    light_source("<feFlood/>", |light| {
        assert!(light.is_none());
        Ok(())
    })?;
    light_source(
        r#"<feFlood/><fePointLight x="2" y="3" z="4"/>"#,
        assert_point,
    )?;
    light_source(
        r#"<feDistantLight azimuth="30" elevation="40"/><fePointLight x="2" y="3" z="4"/>"#,
        assert_distant,
    )?;
    light_source(
        r#"<fePointLight x="2" y="3" z="4"/><feDistantLight azimuth="30" elevation="40"/>"#,
        assert_point,
    )
}
