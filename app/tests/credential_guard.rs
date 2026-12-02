//! D3.3's guard (v0.4.4 spec; plan T4a): a target a vault's config names is written or deleted only
//! when it is `knowlu/<a profile id>/<the block's id>` and not the vault's session target.
//!
//! Pure: nothing here touches a credential store, so it runs on every system and takes no
//! `CREDMAN_LOCK`. Every profile id is generated (`ids::new_id("profile")` has the shape
//! `profiles::id_for` writes), so no test names a person's profile.
use knowlu::credentials::{is_own_login_target, target_for};

fn profile() -> String {
    let id = knowlu_engine::ids::new_id("profile");
    assert!(knowlu::account::is_profile_id(&id), "the generated id has a profile id's shape");
    id
}

/// The vault's session target, written the way the scaffold writes it (`scaffold.rs:683`).
fn session_of(profile_id: &str) -> String {
    target_for(profile_id, "session")
}

fn refused(target: &str, id: &str, session_target: &str) -> String {
    match is_own_login_target(target, id, session_target) {
        Ok(()) => panic!("the guard accepted {target:?} for {id:?}"),
        Err(why) => why,
    }
}

#[test]
fn a_blocks_own_login_target_is_accepted() {
    let me = profile();
    for id in ["zybooks", "vhl"] {
        let target = format!("knowlu/{me}/{id}");
        assert_eq!(is_own_login_target(&target, id, &session_of(&me)), Ok(()), "{target}");
    }
}

/// A restored vault's config names the profile it was made under (spec D3.3, D11). It still passes.
#[test]
fn another_profiles_login_target_is_accepted() {
    let (me, them) = (profile(), profile());
    assert_ne!(me, them);
    for id in ["zybooks", "vhl"] {
        let target = format!("knowlu/{them}/{id}");
        assert_eq!(is_own_login_target(&target, id, &session_of(&me)), Ok(()), "{target}");
    }
}

/// Stop condition 9's first half: the guard never refuses a target an app-made vault names. The app's
/// one writer of those targets is `target_for` over `profiles::id_for` (`scaffold.rs:562`, `:596`).
#[test]
fn every_target_an_app_made_vault_names_is_accepted() {
    let vault = std::path::Path::new("scratch").join(knowlu_engine::ids::new_id("vault"));
    let me = knowlu::profiles::id_for(&vault);
    for id in ["zybooks", "vhl"] {
        assert_eq!(is_own_login_target(&target_for(&me, id), id, &session_of(&me)), Ok(()), "{id}");
    }
}

#[test]
fn a_target_outside_knowlu_is_refused() {
    let me = profile();
    for target in ["git:https://github.com", &format!("another-app/{me}/zybooks"), &format!("knowlux/{me}/zybooks")] {
        let why = refused(target, "zybooks", &session_of(&me));
        assert!(why.contains("knowlu/"), "{target}: {why}");
    }
}

#[test]
fn two_parts_or_four_are_refused() {
    let me = profile();
    for target in [
        "knowlu/zybooks".to_string(),
        format!("knowlu/{me}/zybooks/extra"),
        format!("knowlu/{me}/zybooks/"),
        String::new(),
    ] {
        let why = refused(&target, "zybooks", &session_of(&me));
        assert!(why.contains("three"), "{target:?}: {why}");
    }
}

#[test]
fn a_middle_part_that_is_not_a_profile_id_is_refused() {
    let me = profile();
    for middle in ["test", "..", "", "profile_", "profile_0123456789a", "profile_012345678g", "PROFILE_0123456789"] {
        let target = format!("knowlu/{middle}/zybooks");
        let why = refused(&target, "zybooks", &session_of(&me));
        assert!(why.contains("profile id"), "{target}: {why}");
    }
}

#[test]
fn a_last_part_that_is_not_the_blocks_id_is_refused() {
    let me = profile();
    for (target, id) in [
        (format!("knowlu/{me}/vhl"), "zybooks"),
        (format!("knowlu/{me}/zybooks"), "vhl"),
        (format!("knowlu/{me}/Zybooks"), "zybooks"),
        (format!("knowlu/{me}/zybooks "), "zybooks"),
    ] {
        let why = refused(&target, id, &session_of(&me));
        assert!(why.contains(&format!("'{id}'")), "{target}: {why}");
    }
}

/// The session is never a login: this vault's, and another profile's.
#[test]
fn a_target_ending_in_session_is_refused() {
    let (me, them) = (profile(), profile());
    for owner in [&me, &them] {
        for id in ["zybooks", "vhl"] {
            let target = format!("knowlu/{owner}/session");
            refused(&target, id, &session_of(&me));
        }
    }
}

/// A hand-edited config whose session target and login target are one entry: the login check alone
/// would pass it, so only this rule keeps Sign in again from overwriting the account's session.
#[test]
fn the_vaults_own_session_target_is_refused_even_in_a_login_shape() {
    let me = profile();
    let shared = format!("knowlu/{me}/zybooks");
    let why = refused(&shared, "zybooks", &shared);
    assert!(why.contains("session"), "{why}");
    // Credential Manager does not care about case in a target name, so a session target that differs
    // only in case names the same entry, and is refused the same way.
    let why = refused(&shared, "zybooks", &shared.to_ascii_uppercase());
    assert!(why.contains("session"), "{why}");
}

/// Each refusal names its reason, and no two reasons read alike. Every message quotes the target it
/// refuses, so only the reason after it is compared: five targets alone would make five messages differ.
#[test]
fn each_refusal_names_a_different_reason() {
    let me = profile();
    let session = session_of(&me);
    let reason = |s: String| s.split_once(" login: ").expect("the guard's message shape").1.to_string();
    let reasons = [
        refused("git:https://github.com", "zybooks", &session),
        refused("knowlu/zybooks", "zybooks", &session),
        refused("knowlu/test/zybooks", "zybooks", &session),
        refused(&format!("knowlu/{me}/vhl"), "zybooks", &session),
        refused(&format!("knowlu/{me}/zybooks"), "zybooks", &format!("knowlu/{me}/zybooks")),
    ]
    .map(reason);
    for (i, a) in reasons.iter().enumerate() {
        assert!(!a.is_empty());
        for b in &reasons[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
