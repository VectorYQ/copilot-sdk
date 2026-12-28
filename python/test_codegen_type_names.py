import inspect
import re
import types
from typing import assert_type
from unittest.mock import AsyncMock

import pytest

from copilot import rpc, session_events
from copilot._generated import rpc as generated_rpc
from copilot._generated.rpc import (
    _InternalModelApi,
    _InternalServerSessionsForgeProposalsApi,
    _load_PermissionDecisionApproveForLocationApproval,
    _load_PermissionDecisionApproveForSessionApproval,
    _ModelGetRepositoryPolicyRequest,
    _ModelGetRepositoryPolicyResult,
    _SessionModelGetRepositoryPolicyRequest,
    _SessionModelGetRepositoryPolicyResult,
)
from copilot._generated.session_events import _load_AssistedApprovalAssessment


async def test_repository_policy_accepts_canonical_internal_types():
    client = AsyncMock()
    client.request.return_value = {
        "policy": {
            "globs": ["gpt-*"],
            "fallbackModel": "gpt-5",
            "source": "local",
            "sourceLabel": "local .github/allowed_models.txt",
        }
    }
    request = _ModelGetRepositoryPolicyRequest(cwd="/repo")
    assert_type(request, _SessionModelGetRepositoryPolicyRequest)
    result = await _InternalModelApi(client, "session")._get_repository_policy(request)
    assert_type(result, _ModelGetRepositoryPolicyResult)
    assert isinstance(result, _ModelGetRepositoryPolicyResult)
    assert _SessionModelGetRepositoryPolicyRequest is _ModelGetRepositoryPolicyRequest
    assert _SessionModelGetRepositoryPolicyResult is _ModelGetRepositoryPolicyResult
    assert result.policy.globs == ["gpt-*"]
    assert result.policy.fallback_model == "gpt-5"
    client.request.assert_awaited_once_with(
        "session.model.getRepositoryPolicy", {"sessionId": "session", "cwd": "/repo"}
    )


async def test_model_selection_policy_result_accepts_canonical_consumers():
    client = AsyncMock()
    client.request.return_value = {"ready": True, "models": []}
    result = await rpc.ModelApi(client, "session").get_selection_policy()

    assert isinstance(result, rpc.ModelSelectionPolicy)
    assert rpc.SessionModelGetSelectionPolicyResult is rpc.ModelSelectionPolicy
    client.request.assert_awaited_once_with(
        "session.model.getSelectionPolicy", {"sessionId": "session"}
    )


async def test_model_selection_policy_accepts_internal_snapshot_request():
    assert (
        generated_rpc._SessionModelGetSelectionPolicyRequest
        is generated_rpc._ModelGetSelectionPolicyRequest
    )
    for name in ("ModelGetSelectionPolicyRequest", "ModelSelectionSnapshot"):
        assert not hasattr(rpc, name)
        assert not hasattr(rpc, f"_{name}")
    assert list(inspect.signature(rpc.ModelApi.get_selection_policy).parameters) == [
        "self",
        "timeout",
    ]
    client = AsyncMock()
    client.request.return_value = {"ready": True, "models": []}
    request = generated_rpc._ModelGetSelectionPolicyRequest(
        snapshot=generated_rpc._ModelSelectionSnapshot(
            catalog=[{"id": "gpt-5.4"}], model_id="gpt-5.4"
        )
    )
    await generated_rpc._InternalModelApi(client, "session")._get_selection_policy(request)

    client.request.assert_awaited_once_with(
        "session.model.getSelectionPolicy",
        {
            "sessionId": "session",
            "snapshot": {"modelId": "gpt-5.4", "catalog": [{"id": "gpt-5.4"}]},
        },
    )


def test_next_action_prediction_options_keep_work_iq_positional():
    options = generated_rpc.NextActionPredictionOptions(None, None, None, False)
    assert options.to_dict() == {"workIq": False}


def test_next_action_prediction_suggest_result_leaves_rpc_positional_constructor():
    parameter = inspect.signature(rpc.RPC).parameters["next_action_prediction_suggest_result"]
    assert parameter.kind is inspect.Parameter.KEYWORD_ONLY
    assert parameter.default is None


def test_rpc_additions_preserve_positional_constructor():
    additions = (
        "extensions_set_disabled_request",
        "model_get_selection_policy_request",
        "model_selection_snapshot",
        "session_model_get_selection_policy_request",
    )
    parameters = inspect.signature(rpc.RPC).parameters
    legacy_fields = [
        name
        for name, parameter in parameters.items()
        if name not in additions
        and parameter.kind
        in (inspect.Parameter.POSITIONAL_ONLY, inspect.Parameter.POSITIONAL_OR_KEYWORD)
    ]
    legacy_values = [object() for _ in legacy_fields]
    aggregate = rpc.RPC(*legacy_values)

    for name in (
        "model_list",
        "model_set_allowed_models_request",
        "session_model_get_selection_policy_result",
    ):
        assert getattr(aggregate, name) is legacy_values[legacy_fields.index(name)]

    for name in additions:
        assert parameters[name].kind is inspect.Parameter.KEYWORD_ONLY
        assert parameters[name].default is None
        assert getattr(aggregate, name) is None


def _isolate_rpc_aggregate(monkeypatch, keys):
    # Keep the complete argument list in wire order, stubbing only unrelated conversions.
    def unused(_value):
        return None

    codecs = generated_rpc._fields[rpc.RPC]
    monkeypatch.setitem(
        generated_rpc._fields,
        rpc.RPC,
        tuple(spec if spec[0] in keys else (*spec[:3], unused, unused) for spec in codecs),
    )


def test_rpc_aggregate_fields_preserve_optional_wire_values(monkeypatch):
    fields = {
        "ExtensionsSetDisabledRequest": "extensions_set_disabled_request",
        "ModelGetSelectionPolicyRequest": "model_get_selection_policy_request",
        "ModelSelectionSnapshot": "model_selection_snapshot",
        "SessionModelGetSelectionPolicyRequest": "session_model_get_selection_policy_request",
        "ProviderContextResolveRequest": "provider_context_resolve_request",
        "ProviderContextResolveResult": "provider_context_resolve_result",
        "AgentGeneratedMetadata": "_agent_generated_metadata",
        "AgentMetadataGeneration": "_agent_metadata_generation",
        "AgentMetadataGenerationRequest": "_agent_metadata_generation_request",
        "AgentMetadataGenerationResult": "_agent_metadata_generation_result",
        "AgentMetadataGenerationResultError": "_agent_metadata_generation_result_error",
        "AgentMetadataGenerationResultSuccess": "_agent_metadata_generation_result_success",
        "AgentMetadataModel": "_agent_metadata_model",
        "AgentStartMetadataGenerationRequest": "_agent_start_metadata_generation_request",
        "SessionMcpGetThirdPartyPolicyResult": "session_mcp_get_third_party_policy_result",
    }
    _isolate_rpc_aggregate(monkeypatch, fields)

    for wire in ({}, dict.fromkeys(fields)):
        aggregate = rpc.rpc_from_dict(wire)
        assert all(getattr(aggregate, name) is None for name in fields.values())
        assert fields.keys().isdisjoint(rpc.rpc_to_dict(aggregate))

    snapshot = {"catalog": [{"id": "gpt-5.4"}], "modelId": "gpt-5.4"}
    agent = {"name": "agent", "description": "reviewer", "instructions": "Review"}
    wire = {
        "ExtensionsSetDisabledRequest": {"ids": []},
        "ModelGetSelectionPolicyRequest": {"snapshot": snapshot},
        "ModelSelectionSnapshot": snapshot,
        "SessionModelGetSelectionPolicyRequest": {"snapshot": snapshot},
        "ProviderContextResolveRequest": {"isExplicitSource": True},
        "ProviderContextResolveResult": {
            "configured": False,
            "errors": [],
            "ghesCredentialsIgnoredOfflineOff": False,
            "isGhes": False,
            "warnings": [],
        },
        "AgentGeneratedMetadata": agent,
        "AgentMetadataGeneration": {"generationId": "gen-1"},
        "AgentMetadataGenerationRequest": {"generationId": "gen-2"},
        "AgentMetadataGenerationResult": {"kind": "error", "message": "cancelled"},
        "AgentMetadataGenerationResultError": {"kind": "error", "message": "failed"},
        "AgentMetadataGenerationResultSuccess": {"kind": "success", "agent": agent},
        "AgentMetadataModel": {"id": "m1", "name": "Model"},
        "AgentStartMetadataGenerationRequest": {"description": "reviewer"},
        "SessionMcpGetThirdPartyPolicyResult": False,
    }
    aggregate = rpc.rpc_from_dict(wire)
    for key, name in fields.items():
        value = getattr(aggregate, name)
        if key == "SessionMcpGetThirdPartyPolicyResult":
            assert value is False
        else:
            assert value.to_dict() == wire[key]
    encoded = rpc.rpc_to_dict(aggregate)
    assert {key: encoded[key] for key in fields} == wire
    with pytest.raises(AssertionError):
        rpc.rpc_from_dict({"SessionMcpGetThirdPartyPolicyResult": "false"})


def test_rpc_aggregate_keeps_nullable_primitive_in_legacy_wire_position(monkeypatch):
    # The nullable URL goes to the end of the dataclass signature, but the released
    # decoder passes it positionally between the gist result and the host request.
    wire = {
        "AccountGetGistSupportResult": {"supported": True},
        "AccountGetGitHubApiUrlIfAuthenticatedResult": "https://example.com",
        "AccountGetHostUrlRequest": {"ghHost": "example.com"},
    }
    _isolate_rpc_aggregate(monkeypatch, wire)
    aggregate = rpc.rpc_from_dict(wire)
    assert aggregate.account_get_gist_support_result.supported is True
    assert aggregate.account_get_host_url_request == "https://example.com"
    assert aggregate.account_get_host_url_result.gh_host == "example.com"


def test_user_input_events_preserve_the_positional_text_only_wire_contract():
    completed = session_events.UserInputCompletedData("request", "yes", True)
    assert completed.to_dict() == {
        "requestId": "request",
        "answer": "yes",
        "wasFreeform": True,
    }
    requested = session_events.UserInputRequestedData("Question?", "request", True, ["yes"], "tool")
    assert requested.to_dict() == {
        "question": "Question?",
        "requestId": "request",
        "allowFreeform": True,
        "choices": ["yes"],
        "toolCallId": "tool",
    }


async def test_forge_manifest_retains_nullable_metadata():
    base = {"path": ".github/skills/demo/SKILL.md", "change_type": "added"}
    for metadata in [
        {},
        {"after_hash": None, "before_content": None, "before_hash": None},
        {"after_hash": "after", "before_content": "before", "before_hash": "hash"},
    ]:
        wire = {
            "scope": {"git_root_path": "/repo", "branch_name": "feature"},
            "triggerMode": "on_demand",
            "fingerprint": "hash",
            "manifest": [{**base, **metadata}],
            "summary": {
                "file_count": 1,
                "added_count": 1,
                "modified_count": 0,
                "deleted_count": 0,
                "renamed_count": 0,
            },
        }
        client = AsyncMock()
        client.request.return_value = {"proposal": None}
        api = _InternalServerSessionsForgeProposalsApi(client)
        await api._reconcile(rpc.ForgeProposalReconcileRequest.from_dict(wire))
        client.request.assert_awaited_once_with("sessions.forgeProposals.reconcile", wire)


def test_permission_approval_exports_are_union_aliases():
    approval_exports = [
        name
        for name in rpc.__all__
        if re.fullmatch(r"PermissionDecisionApproveFor.*Approval", name)
    ]
    assert approval_exports

    for name in approval_exports:
        exported = getattr(rpc, name)
        assert isinstance(exported, types.UnionType), (
            f"{name} must be a union alias, not a synthetic dataclass"
        )


def test_permission_approval_union_loaders_deserialize_expected_variants():
    session = _load_PermissionDecisionApproveForSessionApproval(
        {"kind": "commands", "commandIdentifiers": ["git status"]}
    )
    location = _load_PermissionDecisionApproveForLocationApproval({"kind": "read"})

    assert isinstance(session, rpc.PermissionDecisionApproveForSessionApprovalCommands)
    assert isinstance(location, rpc.PermissionDecisionApproveForLocationApprovalRead)


def test_assisted_approval_assessment_is_a_discriminated_union():
    assert isinstance(session_events.AssistedApprovalAssessment, types.UnionType)

    assessment = _load_AssistedApprovalAssessment(
        {
            "status": "completed",
            "recommendation": "requireApproval",
            "rationale": "The command modifies protected files.",
        }
    )

    assert isinstance(
        assessment,
        session_events.AssistedApprovalAssessmentCompleted,
    )
    assert (
        assessment.recommendation
        is session_events.AssistedApprovalCompletedRecommendation.REQUIRE_APPROVAL
    )
    assert assessment.rationale == "The command modifies protected files."
    assert assessment.to_dict() == {
        "status": "completed",
        "recommendation": "requireApproval",
        "rationale": "The command modifies protected files.",
    }

    not_run = _load_AssistedApprovalAssessment({"status": "not-run", "reason": "inactive"})
    assert isinstance(not_run, session_events.AssistedApprovalAssessmentNotRun)
    assert not_run.reason == "inactive"
    assert not_run.to_dict() == {"status": "not-run", "reason": "inactive"}

    pending = rpc.PendingPermissionRequest.from_dict(
        {
            "request": {
                "kind": "commands",
                "canOfferSessionApproval": False,
                "commandIdentifiers": ["git status"],
                "fullCommandText": "git status",
                "intention": "Inspect the repository.",
            },
            "requestId": "permission-1",
            "assistedApprovalAssessment": assessment.to_dict(),
        }
    )
    assert isinstance(
        pending.assisted_approval_assessment,
        session_events.AssistedApprovalAssessmentCompleted,
    )
    assert pending.to_dict()["assistedApprovalAssessment"] == assessment.to_dict()


async def test_account_web_url_types_stay_private_and_preserve_wire_keys():
    for name in ("AccountGetWebURLRequest", "AccountGetWebURLResult"):
        assert not hasattr(generated_rpc, name)
        for spelling in (name, f"_{name}"):
            assert spelling not in generated_rpc.__all__
            assert not hasattr(rpc, spelling)

    client = AsyncMock()
    client.request.return_value = {"url": "https://ghe.example/settings"}
    api = generated_rpc._InternalServerAccountApi(client)
    wire = {"path": "settings", "identity": {"host": "https://ghe.example", "type": "user"}}
    request = generated_rpc._AccountGetWebURLRequest.from_dict(wire)
    assert request.path == "settings"
    assert request.identity == rpc.AuthIdentity("https://ghe.example", rpc.AuthInfoType.USER)
    result = await api._get_web_url(request)
    client.request.assert_awaited_once_with("account.getWebUrl", wire)
    assert isinstance(result, generated_rpc._AccountGetWebURLResult)
    assert result.url == "https://ghe.example/settings"
    assert result.to_dict() == {"url": "https://ghe.example/settings"}
    assert generated_rpc._AccountGetWebURLRequest("settings").to_dict() == {"path": "settings"}


def test_account_deserializes_base_identity_metadata():
    payload = {
        "accountId": "entra:opaque-account",
        "host": "https://login.microsoftonline.com",
        "kind": "entra",
        "supportsInference": False,
        "login": "person@contoso.example",
        "label": "person@contoso.example",
    }
    value = rpc.Account.from_dict(payload)

    assert isinstance(value, rpc.Account)
    assert value.account_id == "entra:opaque-account"
    assert value.label == "person@contoso.example"
    assert value.supports_inference is False
    assert value.to_dict() == payload


def test_catalog_candidate_provenance_serialises_every_catalog_media_type():
    assert not hasattr(rpc, "MediaType")
    for media_type in rpc.CatalogMediaType:
        provenance = rpc.CatalogCandidateProvenance(
            authority="agentfinder.github.com",
            media_type=media_type,
            observed_at="2026-10-13T00:00:00.000Z",
        )
        serialised = provenance.to_dict()
        assert serialised["mediaType"] == media_type.value
        assert rpc.CatalogCandidateProvenance.from_dict(serialised) == provenance


def test_image_availability_preserves_public_session_limit_discriminator():
    assert "SessionLimitPredictionResultKind" in rpc.__all__
    assert rpc.SessionLimitPredictionResultKind is not rpc.ImageToolModelAvailability

    payload = {"kind": "unavailable", "reason": "no_model"}
    result = rpc.SessionLimitPredictionResult.from_dict(payload)
    assert result.kind is rpc.SessionLimitPredictionResultKind.UNAVAILABLE
    assert result.to_dict() == payload

    for value in ("available", "unavailable"):
        kind = rpc.SessionLimitPredictionResultKind(value)
        availability = rpc.ImageToolModelAvailability(value)
        assert kind is not availability
        assert kind.value == availability.value == value
        image_payload = {
            "availability": value,
            "id": "test-image",
            "isDefault": True,
            "name": "Test image",
            "supportedOperations": [],
        }
        image = rpc.ImageToolModel.from_dict(image_payload)
        assert image.availability is availability
        assert image.to_dict() == image_payload
