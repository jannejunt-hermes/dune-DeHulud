"""The current game version as the tests know it, typed independently of the application tables: replace these
values after a game update. The slots are RVAs."""
BUILD, TIMESTAMP, SIZE_OF_IMAGE = "27483329", 1797530075, 219643904     # PE TimeDateStamp, PE SizeOfImage
IDENTITY = (TIMESTAMP, SIZE_OF_IMAGE)
GWORLD                = 0xC462EE8  # GWorld slot
CLS_WORLD             = 0xC4628C8  # UWorld class slot
CLS_GAME_INSTANCE     = 0xC4315F0  # UGameInstance class slot
CLS_LOCAL_PLAYER      = 0xC441130  # ULocalPlayer class slot
CLS_PLAYER_CONTROLLER = 0xC44EB00  # APlayerController class slot
CLS_CHARACTER         = 0xC0F6DD8  # ADuneCharacter class slot
CLS_PLAYER_CHARACTER  = 0xC100278  # ADunePlayerCharacter class slot
CLS_VEHICLE           = 0xC1779A0  # ADuneVehicle class slot
CLS_THREAT            = 0xC16BD38  # USandwormThreatSourceComponent class slot
CLS_ATTRIBUTES        = 0xC0D2150  # UDuneCharacterAttributeSet class slot
CLS_DUNE_CONTROLLER   = 0xC102860  # ADunePlayerController class slot
CLS_COORDINATOR       = 0xC15C3A0  # UInventoryCoordinator class slot
CHUNKS                = 0xC2C77B0  # GUObjectArray.ObjObjects.Objects
COUNT                 = 0xC2C77C4  # GUObjectArray.ObjObjects.NumElements
