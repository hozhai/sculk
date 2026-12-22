use serenity::builder::{CreateEmbed, CreateEmbedFooter};
use serenity::model::Colour;
use serenity::model::guild::Member;

use crate::config;
use crate::constants::misc::SCULK_VERSION;

pub fn is_user_admin(member: Member) -> bool {
    let admin_roles = config::get()
        .permission
        .admin_roles
        .iter()
        .filter_map(|id| id.parse::<u64>().ok())
        .collect::<Vec<_>>();
    let member_roles = member
        .roles
        .iter()
        .map(|role| role.get())
        .collect::<Vec<_>>();

    member_roles
        .iter()
        .any(|role_id| admin_roles.contains(role_id))
}

pub enum DefaultEmbedEnum {
    Regular,
    Failure,
}

pub fn get_default_embed(embed_type: DefaultEmbedEnum) -> CreateEmbed {
    match embed_type {
        DefaultEmbedEnum::Regular => {
            let hex = config::get().branding.color.trim_start_matches('#');
            let color = u32::from_str_radix(hex, 16)
                .map(Colour::from)
                .unwrap_or(Colour::BLURPLE);
            CreateEmbed::new()
                .color(color)
                .footer(CreateEmbedFooter::new(format!(
                    "Running on {} {}",
                    config::get().branding.name,
                    SCULK_VERSION
                )))
        }
        DefaultEmbedEnum::Failure => {
            let hex = config::get().branding.color_fail.trim_start_matches('#');
            let color = u32::from_str_radix(hex, 16)
                .map(Colour::from)
                .unwrap_or(Colour::BLURPLE);
            CreateEmbed::new()
                .color(color)
                .footer(CreateEmbedFooter::new(format!(
                    "Running on {} {}",
                    config::get().branding.name,
                    SCULK_VERSION
                )))
        }
    }
}
