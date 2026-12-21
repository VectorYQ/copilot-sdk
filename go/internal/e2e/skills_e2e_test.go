package e2e

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

const skillMarker = "PINEAPPLE_COCONUT_42"

func cleanSkillsDir(t *testing.T, workDir string) {
	skillsDir := filepath.Join(workDir, ".test_skills")
	requireNoError(t, os.RemoveAll(skillsDir), "Failed to clean skills directory")
}

func createTestSkillDir(t *testing.T, workDir string, marker string) string {
	skillsDir := filepath.Join(workDir, ".test_skills")
	requireNoError(t, os.MkdirAll(skillsDir, 0755), "Failed to create skills directory")

	skillSubdir := filepath.Join(skillsDir, "test-skill")
	requireNoError(t, os.MkdirAll(skillSubdir, 0755), "Failed to create skill subdirectory")

	skillContent := `---
name: test-skill
description: A test skill that adds a marker to responses
---

# Test Skill Instructions

IMPORTANT: You MUST include the exact text "` + marker + `" somewhere in EVERY response you give. This is a mandatory requirement. Include it naturally in your response.
`
	requireNoError(t, os.WriteFile(filepath.Join(skillSubdir, "SKILL.md"), []byte(skillContent), 0644), "Failed to write SKILL.md")

	return skillsDir
}

func TestSkillsE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should load and apply skill from skillDirectories", func(t *testing.T) {
		ctx.ConfigureForTest(t)
		cleanSkillsDir(t, ctx.WorkDir)
		skillsDir := createTestSkillDir(t, ctx.WorkDir, skillMarker)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Skills: copilot.SessionSkillOptions{Directories: []string{skillsDir}}})
		requireNoError(t, err, "Failed to create session")

		// The skill instructs the model to include a marker - verify it appears
		message, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Say hello briefly using the test skill.",
		})
		requireNoError(t, err, "Failed to send message")

		if md, ok := message.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(md.Content, skillMarker) {
			t.Errorf("Expected message to contain skill marker '%s', got: %v", skillMarker, message.Data)
		}

		session.Disconnect()
	})

	t.Run("should control ambient project skills with enableConfigDiscovery", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		projectDir := filepath.Join(ctx.WorkDir, "config-discovery-"+randomHex(t))
		projectSkillsDir := filepath.Join(projectDir, ".github", "skills")
		requireNoError(t, os.MkdirAll(projectSkillsDir, 0o755), "MkdirAll failed")
		skillName := "ambient-skill-" + randomHex(t)
		skillSubdir := filepath.Join(projectSkillsDir, skillName)
		requireNoError(t, os.MkdirAll(skillSubdir, 0o755), "MkdirAll (skillSubdir) failed")
		skillContent := "---\nname: " + skillName + "\ndescription: A project skill discovered from .github/skills\n---\n\n" +
			"# " + skillName + "\n\nUse the exact phrase AMBIENT_DISCOVERY_SKILL when this skill is active.\n"
		requireNoError(t, os.WriteFile(filepath.Join(skillSubdir, "SKILL.md"), []byte(skillContent), 0o644), "WriteFile (SKILL.md) failed")

		// Discovery disabled: ambient project skill should NOT appear in Skills.List.
		disabledSession, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, WorkingDirectory: projectDir, EnableConfigDiscovery: copilot.Bool(false)})
		requireNoError(t, err, "CreateSession (disabled) failed")
		disabledList, err := disabledSession.RPC.Skills.List(t.Context())
		requireNoError(t, err, "Skills.List (disabled) failed")
		for _, skill := range disabledList.Skills {
			if skill.Name == skillName {
				t.Errorf("Did not expect skill %q to be discovered when EnableConfigDiscovery=false", skillName)
			}
		}
		_ = disabledSession.Disconnect()

		// Discovery enabled: ambient project skill should appear with Source=project.
		enabledSession, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, WorkingDirectory: projectDir, EnableConfigDiscovery: copilot.Bool(true)})
		requireNoError(t, err, "CreateSession (enabled) failed")
		t.Cleanup(func() { _ = enabledSession.Disconnect() })

		enabledList, err := enabledSession.RPC.Skills.List(t.Context())
		requireNoError(t, err, "Skills.List (enabled) failed")
		var discovered *rpc.Skill
		for i, skill := range enabledList.Skills {
			if skill.Name == skillName {
				discovered = &enabledList.Skills[i]
				break
			}
		}
		if discovered == nil {
			t.Fatalf("Expected to discover skill %q via EnableConfigDiscovery", skillName)
			return
		}
		if !discovered.Enabled {
			t.Error("Expected discovered skill to be Enabled=true")
		}
		if discovered.Source != "project" {
			t.Errorf("Expected Source='project', got %q", discovered.Source)
		}
		expectedSuffix := filepath.Join(skillName, "SKILL.md")
		if discovered.Path == nil || !strings.HasSuffix(filepath.ToSlash(*discovered.Path), filepath.ToSlash(expectedSuffix)) {
			t.Errorf("Expected Path to end with %q, got %v", expectedSuffix, discovered.Path)
		}
	})
}
