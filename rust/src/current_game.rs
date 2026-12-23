//! Tests only: the current game version as the tests know it, typed independently of the application tables:
//! replace these values after a game update. The slots are RVAs.
#![allow(dead_code)]

pub const BUILD: &str = "27483329";
pub const TIMESTAMP: u32 = 1797530075;
pub const SIZE_OF_IMAGE: u32 = 219643904;
pub const IDENTITY: (u32, u32) = (TIMESTAMP, SIZE_OF_IMAGE);
pub const GWORLD: u64 = 0xC462EE8; // GWorld slot
pub const CLS_WORLD: u64 = 0xC4628C8; // UWorld class slot
pub const CLS_GAME_INSTANCE: u64 = 0xC4315F0; // UGameInstance class slot
pub const CLS_LOCAL_PLAYER: u64 = 0xC441130; // ULocalPlayer class slot
pub const CLS_PLAYER_CONTROLLER: u64 = 0xC44EB00; // APlayerController class slot
pub const CLS_CHARACTER: u64 = 0xC0F6DD8; // ADuneCharacter class slot
pub const CLS_PLAYER_CHARACTER: u64 = 0xC100278; // ADunePlayerCharacter class slot
pub const CLS_VEHICLE: u64 = 0xC1779A0; // ADuneVehicle class slot
pub const CLS_THREAT: u64 = 0xC16BD38; // USandwormThreatSourceComponent class slot
pub const CLS_ATTRIBUTES: u64 = 0xC0D2150; // UDuneCharacterAttributeSet class slot
pub const CLS_DUNE_CONTROLLER: u64 = 0xC102860; // ADunePlayerController class slot
pub const CLS_COORDINATOR: u64 = 0xC15C3A0; // UInventoryCoordinator class slot
pub const CHUNKS: u64 = 0xC2C77B0; // GUObjectArray.ObjObjects.Objects
pub const COUNT: u64 = 0xC2C77C4; // GUObjectArray.ObjObjects.NumElements
