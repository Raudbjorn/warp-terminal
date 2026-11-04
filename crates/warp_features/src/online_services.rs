use crate::FeatureFlag;

pub(super) fn is_online_services_only(feature: FeatureFlag) -> bool {
    matches!(
        feature,
        FeatureFlag::Autoupdate
            | FeatureFlag::CloudObjects
            | FeatureFlag::FetchChannelVersionsFromWarpServer
            | FeatureFlag::CreatingSharedSessions
            | FeatureFlag::ViewingSharedSessions
            | FeatureFlag::AgentModeWorkflows
            | FeatureFlag::PromptSuggestionsViaMAA
            | FeatureFlag::AutoupdateUIRevamp
            | FeatureFlag::AIMemories
            | FeatureFlag::AgentModePrimaryXML
            | FeatureFlag::AgentModePrePlanXML
            | FeatureFlag::AgentOnboarding
            | FeatureFlag::SuggestedAgentModeWorkflows
            | FeatureFlag::ForceLogin
            | FeatureFlag::UsageBasedPricing
            | FeatureFlag::DriveObjectsAsContext
            | FeatureFlag::CloudEnvironments
            | FeatureFlag::CreateEnvironmentSlashCommand
            | FeatureFlag::ProviderCommand
            | FeatureFlag::IntegrationCommand
            | FeatureFlag::ArtifactCommand
            | FeatureFlag::AgentSharedSessions
            | FeatureFlag::AmbientAgentsCommandLine
            | FeatureFlag::ScheduledAmbientAgents
            | FeatureFlag::CloudMode
            | FeatureFlag::CloudModeFromLocalSession
            | FeatureFlag::CloudModeImageContext
            | FeatureFlag::HandoffCloudCloud
            | FeatureFlag::HandoffLocalCloud
            | FeatureFlag::CloudModeHostSelector
            | FeatureFlag::WarpManagedSecrets
            | FeatureFlag::TeamApiKeys
            | FeatureFlag::CloudConversations
            | FeatureFlag::AmbientAgentsRTC
            | FeatureFlag::ConversationArtifacts
            | FeatureFlag::SyncAmbientPlans
            | FeatureFlag::AgentManagementView
            | FeatureFlag::AgentManagementDetailsView
            | FeatureFlag::InteractiveConversationManagementView
            | FeatureFlag::AgentModeComputerUse
            | FeatureFlag::OzPlatformSkills
            | FeatureFlag::OzIdentityFederation
            | FeatureFlag::OzLaunchModal
            | FeatureFlag::OpenWarpLaunchModal
            | FeatureFlag::ConversationsAsContext
            | FeatureFlag::OrchestrationLaunchModal
            | FeatureFlag::TransferControlTool
            | FeatureFlag::AgentHarness
            | FeatureFlag::OzHandoff
            | FeatureFlag::ConversationApi
            | FeatureFlag::HOAOnboardingFlow
            | FeatureFlag::HOARemoteControl
            | FeatureFlag::HOANotifications
            | FeatureFlag::CloudModeSetupV2
            | FeatureFlag::CloudModeInputV2
            | FeatureFlag::APIKeyManagement
            | FeatureFlag::CloudAgentRunners
    )
}
