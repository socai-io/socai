//! Managed socai services shared by the CLI and desktop app.

mod asr;
mod auth;
mod billing;
mod browser;
mod google;
mod growth;
mod guest;
mod wechat;
pub use growth::{
    cancel_scheduled_task, create_conversation_share, create_promotion_invites,
    create_scheduled_task, delete_scheduled_task, promotion, revoke_conversation_share,
    scheduled_tasks, update_scheduled_task, ConversationShare, ConversationShareInput,
    ConversationShareSource, ConversationShareTurn, Promotion, PromotionInvite, ScheduledTask,
    ScheduledTaskInput,
};
pub use guest::{
    is_guest_task, llm_gateway_config_for_task, prepare_account_task, prepare_guest_trial,
    GuestTrialGuard,
};

pub use asr::{cloud_asr_access_rejected, transcribe_audio_file, CloudAsrResult};
pub use auth::{
    activate, activate_with_base_url, auth_session, authentication_rejected, hosted_llm_selected,
    llm_gateway_config, logout, pro_activated, redeem_invite, send_sms_code,
    set_hosted_llm_selected, status, take_hosted_llm_default, verify_sms_code, AuthSession,
    CloudCredentials, CloudStatus, InviteRedemption, LlmGatewayConfig, SmsChallengeResponse,
};
pub use billing::{
    cancel_stripe_subscription, create_alipay_order, create_stripe_order, create_wechat_order,
    mock_recharge, paid_asr_access, payment_order, payment_plan, settle_llm_task, wallet_balance,
    LlmSettlement, PaidAsrAccess, PaymentOrder, PaymentPlan, RechargeReceipt, WalletBalance,
};
pub use browser::{create_browser_session, release_browser_session, BrowserSessionInfo};
pub use google::sign_in_with_google;
pub use wechat::sign_in_with_wechat;

pub(crate) use auth::{telemetry_account_snapshot, AccountTelemetrySnapshot};
