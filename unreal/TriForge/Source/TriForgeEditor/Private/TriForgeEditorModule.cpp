#include "Modules/ModuleManager.h"
#include "ToolMenus.h"
#include "Misc/MessageDialog.h"
#include "Styling/AppStyle.h"

class FTriForgeEditorModule final : public IModuleInterface
{
public:
    virtual void StartupModule() override
    {
        UToolMenus::RegisterStartupCallback(
            FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FTriForgeEditorModule::RegisterMenus));
    }

    virtual void ShutdownModule() override
    {
        if (UToolMenus::IsToolMenusAvailable())
        {
            UToolMenus::UnRegisterStartupCallback(this);
            UToolMenus::UnregisterOwner(this);
        }
    }

private:
    void RegisterMenus()
    {
        UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
        FToolMenuSection& Section = Menu->FindOrAddSection("TRI-FORGE");
        Section.AddMenuEntry(
            "TriForgeStatus",
            FText::FromString(TEXT("TRI-FORGE Status")),
            FText::FromString(TEXT("Show TRI-FORGE plugin implementation status.")),
            FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"),
            FUIAction(FExecuteAction::CreateRaw(this, &FTriForgeEditorModule::ShowStatus)));
    }

    void ShowStatus()
    {
        FMessageDialog::Open(
            EAppMsgType::Ok,
            FText::FromString(TEXT("TRI-FORGE Unreal plugin scaffold is loaded. Asset compilation, .tsp import, and rendering are not implemented yet.")));
    }
};

IMPLEMENT_MODULE(FTriForgeEditorModule, TriForgeEditor)
