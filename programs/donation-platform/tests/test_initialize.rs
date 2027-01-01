use {
    anchor_lang::{
        prelude::*,
        solana_program::{instruction::Instruction, system_program},
        InstructionData, ToAccountMetas,
    },
    litesvm::{types::TransactionResult, LiteSVM},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    std::{assert_eq, println},
};

use donation_platform::constants::*;

fn send(svm: &mut LiteSVM, instruction: Instruction, signer: &Keypair) -> TransactionResult {
    svm.expire_blockhash();
    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&signer.pubkey()),
        &svm.latest_blockhash(),
    );
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx)
}

fn setup() -> (Pubkey, Keypair, Keypair, Pubkey, Pubkey, LiteSVM, u64) {
    let program_id = donation_platform::id();
    let payer = Keypair::new();
    let donar = Keypair::new();
    let camp_id: u64 = 12;

    let donat_camp = Pubkey::find_program_address(
        &[
            DONATE_SEED,
            payer.pubkey().as_ref(),
            camp_id.to_le_bytes().as_ref(),
        ],
        &program_id,
    )
    .0;
    let donation = Pubkey::find_program_address(
        &[DONATION_SEED, donat_camp.as_ref(), donar.pubkey().as_ref()],
        &program_id,
    )
    .0;

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/donation_platform.so"
    ));
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 5 * 1_000_000_000).unwrap();
    svm.airdrop(&donar.pubkey(), 3000 * 1_000_000_000).unwrap();

    (program_id, payer, donar, donat_camp, donation, svm, camp_id)
}

#[test]
fn test_start() {
    let (program_id, payer, donar, donat_camp, donation, mut svm, camp_id) = setup();

    let before = svm.get_balance(&payer.pubkey()).unwrap();

    let deadline = svm.get_sysvar::<Clock>().unix_timestamp + 36000i64;
    let goal: u64 = 1200 * 1_000_000_000;
    let amount: u64 = 20 * 1_000_000_000;

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Start {
            camp_id,
            deadline,
            goal,
        }
        .data(),
        donation_platform::accounts::StartCampaign {
            author: payer.pubkey(),
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Donate { amount }.data(),
        donation_platform::accounts::DonationTo {
            sender: donar.pubkey(),
            donation: donation,
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &donar);
    println!("{:#?}", res);
    assert!(res.is_ok());
    let account = svm.get_account(&donat_camp).expect(&"campaign note found");
    let campaign =
        donation_platform::state::Campaign::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(campaign.raised, amount);

    let account = svm.get_account(&donation).expect(&"donation note found");
    let donate =
        donation_platform::state::Donation::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(donate.amount, amount);

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Claim {}.data(),
        donation_platform::accounts::Claim {
            author: payer.pubkey(),
            campaign: donat_camp,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_err());

    let mut clock: Clock = svm.get_sysvar();
    clock.unix_timestamp += 37000;
    svm.set_sysvar(&clock);

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Claim {}.data(),
        donation_platform::accounts::Claim {
            author: payer.pubkey(),
            campaign: donat_camp,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let after = svm.get_balance(&payer.pubkey()).unwrap();
    assert!(after > before + amount - 4_000_000);
}

#[test]
fn test_refund() {
    let (program_id, payer, donar, donat_camp, donation, mut svm, camp_id) = setup();

    let deadline = svm.get_sysvar::<Clock>().unix_timestamp + 36000i64;
    let goal: u64 = 1200 * 1_000_000_000;
    let amount: u64 = 20 * 1_000_000_000;

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Start {
            camp_id,
            deadline,
            goal,
        }
        .data(),
        donation_platform::accounts::StartCampaign {
            author: payer.pubkey(),
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Donate { amount }.data(),
        donation_platform::accounts::DonationTo {
            sender: donar.pubkey(),
            donation: donation,
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &donar);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let account = svm.get_account(&donat_camp).expect(&"campaign note found");
    let campaign =
        donation_platform::state::Campaign::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(campaign.raised, amount);

    let account = svm.get_account(&donation).expect(&"donation note found");
    let donate =
        donation_platform::state::Donation::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(donate.amount, amount);

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Refund {}.data(),
        donation_platform::accounts::Refund {
            sender: donar.pubkey(),
            campaign: donat_camp,
            donation: donation,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &donar);
    println!("{:#?}", res);
    assert!(res.is_err());

    let mut clock: Clock = svm.get_sysvar();
    clock.unix_timestamp += 37000;
    svm.set_sysvar(&clock);

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Refund {}.data(),
        donation_platform::accounts::Refund {
            sender: donar.pubkey(),
            campaign: donat_camp,
            donation: donation,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &donar);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let account = svm.get_account(&donation);
    assert_eq!(account, None);
}

#[test]
fn test_reclaim_try() {
    let (program_id, payer, donar, donat_camp, donation, mut svm, camp_id) = setup();

    let deadline = svm.get_sysvar::<Clock>().unix_timestamp + 36000i64;
    let goal: u64 = 1200 * 1_000_000_000;
    let amount: u64 = 20 * 1_000_000_000;

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Start {
            camp_id,
            deadline,
            goal,
        }
        .data(),
        donation_platform::accounts::StartCampaign {
            author: payer.pubkey(),
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Donate { amount }.data(),
        donation_platform::accounts::DonationTo {
            sender: donar.pubkey(),
            donation: donation,
            campaign: donat_camp,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );

    let res = send(&mut svm, instruction, &donar);
    println!("{:#?}", res);
    assert!(res.is_ok());
    let account = svm.get_account(&donat_camp).expect(&"campaign note found");
    let campaign =
        donation_platform::state::Campaign::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(campaign.raised, amount);

    let account = svm.get_account(&donation).expect(&"donation note found");
    let donate =
        donation_platform::state::Donation::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(donate.amount, amount);

    let mut clock: Clock = svm.get_sysvar();
    clock.unix_timestamp += 37000;
    svm.set_sysvar(&clock);

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Claim {}.data(),
        donation_platform::accounts::Claim {
            author: payer.pubkey(),
            campaign: donat_camp,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_ok());

    let instruction = Instruction::new_with_bytes(
        program_id,
        &donation_platform::instruction::Claim {}.data(),
        donation_platform::accounts::Claim {
            author: payer.pubkey(),
            campaign: donat_camp,
        }
        .to_account_metas(None),
    );
    let res = send(&mut svm, instruction, &payer);
    println!("{:#?}", res);
    assert!(res.is_err());
}
