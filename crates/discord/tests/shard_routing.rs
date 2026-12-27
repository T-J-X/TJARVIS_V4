use serde_json::json;
use tjarvis_discord::gateway::{GatewayConfig, GuildShardRouting, ShardCountSource};

#[test]
fn zero_count_yields_neither_a_router_nor_a_plan() {
    assert!(GuildShardRouting::new(0).is_none());
    let mut config = GatewayConfig::for_development();
    config.shard_count = 0;
    assert!(config.shard_plan().is_none());

    // Deserialization does not replace an invalid count with a usable default.
    let wire = serde_json::to_value(&config).unwrap();
    assert_eq!(wire["shard_count"], json!(0));
    let parsed: GatewayConfig = serde_json::from_value(wire).unwrap();
    assert!(parsed.shard_plan().is_none());
    assert!(GuildShardRouting::new(parsed.shard_count).is_none());
}

#[test]
fn routing_matches_the_discord_formula_including_64_bit_boundaries() {
    for count in [1, 2, 3, 17, 64, 1024, u32::MAX] {
        let router = GuildShardRouting::new(count).unwrap();
        for guild in [
            0,
            1,
            (1 << 22) - 1,
            1 << 22,
            (1 << 22) + 1,
            1 << 63,
            u64::MAX,
        ] {
            // Division provides an independent reference for the 22-bit shift.
            let expected = (guild / 4_194_304) % u64::from(count);
            let actual = router.guild_to_shard(guild);
            assert_eq!(u64::from(actual), expected);
            assert!(actual < count);
        }
    }
}

#[test]
fn each_valid_plan_has_the_exact_shards_reachable_by_its_router() {
    for (source, count) in [
        (ShardCountSource::Manual, 1),
        (ShardCountSource::DiscordRecommended, 7),
        (ShardCountSource::Autoscale, 13),
    ] {
        let config = GatewayConfig {
            shard_count: count,
            shard_count_source: source,
            instance_id: "fixture-worker".into(),
            ..GatewayConfig::for_development()
        };
        let plan = config.shard_plan().unwrap();
        let router = GuildShardRouting::new(count).unwrap();
        assert_eq!(plan.source.as_str(), config.shard_count_source.as_str());
        assert_eq!(plan.shard_count, count);
        assert_eq!(plan.planned_shards.len(), count as usize);
        for (id, spec) in (0..count).zip(plan.planned_shards) {
            assert_eq!(spec.shard_id, id);
            assert_eq!(spec.shard_count, count);
            assert_eq!(spec.owner_instance_id.as_deref(), Some("fixture-worker"));
            for offset in [0, count, 2 * count] {
                assert_eq!(router.guild_to_shard(u64::from(id + offset) << 22), id);
            }
        }
    }
}
