

import { AbstractBaboonJsonCodecs, AbstractBaboonUebaCodecs, BaboonBinCodec, BaboonJsonCodec, BaboonDomainVersion, BaboonMeta, Lazy } from '../../BaboonSharedRuntime';
import type { AbstractBaboonConversions } from '../../BaboonSharedRuntime';
import { BaboonCodecsFacade } from '../../BaboonCodecsFacade';
import { Answer, Answer_JsonCodec, Answer_UEBACodec } from './Answer';
import { ArchiveInfo, ArchiveInfo_JsonCodec, ArchiveInfo_UEBACodec } from './ArchiveInfo';
import { Artifact, Artifact_JsonCodec, Artifact_UEBACodec } from './Artifact';
import { ArtifactChange, ArtifactChange_JsonCodec, ArtifactChange_UEBACodec } from './ArtifactChange';
import { ArtifactTarget, ArtifactTarget_JsonCodec, ArtifactTarget_UEBACodec } from './ArtifactTarget';
import { ArtifactUpdate, ArtifactUpdate_JsonCodec, ArtifactUpdate_UEBACodec } from './ArtifactUpdate';
import { ArtifactVersion, ArtifactVersion_JsonCodec, ArtifactVersion_UEBACodec } from './ArtifactVersion';
import { AttentionItem, AttentionItem_JsonCodec, AttentionItem_UEBACodec } from './AttentionItem';
import { Author, Author_JsonCodec, Author_UEBACodec } from './Author';
import { BranchCounts, BranchCounts_JsonCodec, BranchCounts_UEBACodec } from './BranchCounts';
import { Budget, Budget_JsonCodec, Budget_UEBACodec } from './Budget';
import { BudgetReceipt, BudgetReceipt_JsonCodec, BudgetReceipt_UEBACodec } from './BudgetReceipt';
import { ContextBlocker, ContextBlocker_JsonCodec, ContextBlocker_UEBACodec } from './ContextBlocker';
import { ContextDecision, ContextDecision_JsonCodec, ContextDecision_UEBACodec } from './ContextDecision';
import { ContextEvidence, ContextEvidence_JsonCodec, ContextEvidence_UEBACodec } from './ContextEvidence';
import { ContextFinding, ContextFinding_JsonCodec, ContextFinding_UEBACodec } from './ContextFinding';
import { ContextFlow, ContextFlow_JsonCodec, ContextFlow_UEBACodec } from './ContextFlow';
import { ContextPass, ContextPass_JsonCodec, ContextPass_UEBACodec } from './ContextPass';
import { ContextTask, ContextTask_JsonCodec, ContextTask_UEBACodec } from './ContextTask';
import { Continuation, Continuation_JsonCodec, Continuation_UEBACodec } from './Continuation';
import { Coverage, Coverage_JsonCodec, Coverage_UEBACodec } from './Coverage';
import { DashboardCounts, DashboardCounts_JsonCodec, DashboardCounts_UEBACodec } from './DashboardCounts';
import { DatabaseHeader, DatabaseHeader_JsonCodec, DatabaseHeader_UEBACodec } from './DatabaseHeader';
import { DecisionSummary, DecisionSummary_JsonCodec, DecisionSummary_UEBACodec } from './DecisionSummary';
import { Event, Event_JsonCodec, Event_UEBACodec } from './Event';
import { EventData, EventData_JsonCodec, EventData_UEBACodec } from './EventData';
import { Failure, Failure_JsonCodec, Failure_UEBACodec } from './Failure';
import { FailureDetail, FailureDetail_JsonCodec, FailureDetail_UEBACodec } from './FailureDetail';
import { Flow, Flow_JsonCodec, Flow_UEBACodec } from './Flow';
import { FlowSummary, FlowSummary_JsonCodec, FlowSummary_UEBACodec } from './FlowSummary';
import { Highlight, Highlight_JsonCodec, Highlight_UEBACodec } from './Highlight';
import { LinkPeer, LinkPeer_JsonCodec, LinkPeer_UEBACodec } from './LinkPeer';
import { ListedLink, ListedLink_JsonCodec, ListedLink_UEBACodec } from './ListedLink';
import { MoreAttention, MoreAttention_JsonCodec, MoreAttention_UEBACodec } from './MoreAttention';
import { Move, Move_JsonCodec, Move_UEBACodec } from './Move';
import { NotePreview, NotePreview_JsonCodec, NotePreview_UEBACodec } from './NotePreview';
import { OpenPass, OpenPass_JsonCodec, OpenPass_UEBACodec } from './OpenPass';
import { OptionPreview, OptionPreview_JsonCodec, OptionPreview_UEBACodec } from './OptionPreview';
import { PassReference, PassReference_JsonCodec, PassReference_UEBACodec } from './PassReference';
import { PendingDecision, PendingDecision_JsonCodec, PendingDecision_UEBACodec } from './PendingDecision';
import { PreviousFlow, PreviousFlow_JsonCodec, PreviousFlow_UEBACodec } from './PreviousFlow';
import { ProjectSummary, ProjectSummary_JsonCodec, ProjectSummary_UEBACodec } from './ProjectSummary';
import { ReviewGate, ReviewGate_JsonCodec, ReviewGate_UEBACodec } from './ReviewGate';
import { SearchHit, SearchHit_JsonCodec, SearchHit_UEBACodec } from './SearchHit';
import { TagCount, TagCount_JsonCodec, TagCount_UEBACodec } from './TagCount';
import { TaskCounts, TaskCounts_JsonCodec, TaskCounts_UEBACodec } from './TaskCounts';
import { TaskDetail, TaskDetail_JsonCodec, TaskDetail_UEBACodec } from './TaskDetail';
import { TaskLink, TaskLink_JsonCodec, TaskLink_UEBACodec } from './TaskLink';
import { TaskNote, TaskNote_JsonCodec, TaskNote_UEBACodec } from './TaskNote';
import { TaskPatch, TaskPatch_JsonCodec, TaskPatch_UEBACodec } from './TaskPatch';
import { TaskReceipt, TaskReceipt_JsonCodec, TaskReceipt_UEBACodec } from './TaskReceipt';
import { TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec } from './TaskRef';
import { TaskStatusChange, TaskStatusChange_JsonCodec, TaskStatusChange_UEBACodec } from './TaskStatusChange';
import { TaskStatusHistory, TaskStatusHistory_JsonCodec, TaskStatusHistory_UEBACodec } from './TaskStatusHistory';
import { TaskSummary, TaskSummary_JsonCodec, TaskSummary_UEBACodec } from './TaskSummary';
import { TaskTarget, TaskTarget_JsonCodec, TaskTarget_UEBACodec } from './TaskTarget';
import { TextChange, TextChange_JsonCodec, TextChange_UEBACodec } from './TextChange';
import { UnavailableProject, UnavailableProject_JsonCodec, UnavailableProject_UEBACodec } from './UnavailableProject';
import { UnavailableSource, UnavailableSource_JsonCodec, UnavailableSource_UEBACodec } from './UnavailableSource';
import { UploadStatusInfo, UploadStatusInfo_JsonCodec, UploadStatusInfo_UEBACodec } from './UploadStatusInfo';
import { Wait, Wait_JsonCodec, Wait_UEBACodec } from './Wait';
import { Err as ActivityserviceRecapErr, Err_JsonCodec as ActivityserviceRecapErr_JsonCodec, Err_UEBACodec as ActivityserviceRecapErr_UEBACodec } from './activity-service/recap/err';
import { In as ActivityserviceRecapIn, In_JsonCodec as ActivityserviceRecapIn_JsonCodec, In_UEBACodec as ActivityserviceRecapIn_UEBACodec } from './activity-service/recap/in';
import { Out as ActivityserviceRecapOut, Out_JsonCodec as ActivityserviceRecapOut_JsonCodec, Out_UEBACodec as ActivityserviceRecapOut_UEBACodec } from './activity-service/recap/out';
import { Err as ActivityserviceTimelineErr, Err_JsonCodec as ActivityserviceTimelineErr_JsonCodec, Err_UEBACodec as ActivityserviceTimelineErr_UEBACodec } from './activity-service/timeline/err';
import { In as ActivityserviceTimelineIn, In_JsonCodec as ActivityserviceTimelineIn_JsonCodec, In_UEBACodec as ActivityserviceTimelineIn_UEBACodec } from './activity-service/timeline/in';
import { Out as ActivityserviceTimelineOut, Out_JsonCodec as ActivityserviceTimelineOut_JsonCodec, Out_UEBACodec as ActivityserviceTimelineOut_UEBACodec } from './activity-service/timeline/out';
import { Err as ArtifactserviceArtifactaddErr, Err_JsonCodec as ArtifactserviceArtifactaddErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactaddErr_UEBACodec } from './artifact-service/artifactadd/err';
import { In as ArtifactserviceArtifactaddIn, In_JsonCodec as ArtifactserviceArtifactaddIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactaddIn_UEBACodec } from './artifact-service/artifactadd/in';
import { Out as ArtifactserviceArtifactaddOut, Out_JsonCodec as ArtifactserviceArtifactaddOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactaddOut_UEBACodec } from './artifact-service/artifactadd/out';
import { Err as ArtifactserviceArtifactdeleteErr, Err_JsonCodec as ArtifactserviceArtifactdeleteErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactdeleteErr_UEBACodec } from './artifact-service/artifactdelete/err';
import { In as ArtifactserviceArtifactdeleteIn, In_JsonCodec as ArtifactserviceArtifactdeleteIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactdeleteIn_UEBACodec } from './artifact-service/artifactdelete/in';
import { Out as ArtifactserviceArtifactdeleteOut, Out_JsonCodec as ArtifactserviceArtifactdeleteOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactdeleteOut_UEBACodec } from './artifact-service/artifactdelete/out';
import { Err as ArtifactserviceArtifactlinkErr, Err_JsonCodec as ArtifactserviceArtifactlinkErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactlinkErr_UEBACodec } from './artifact-service/artifactlink/err';
import { In as ArtifactserviceArtifactlinkIn, In_JsonCodec as ArtifactserviceArtifactlinkIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactlinkIn_UEBACodec } from './artifact-service/artifactlink/in';
import { Out as ArtifactserviceArtifactlinkOut, Out_JsonCodec as ArtifactserviceArtifactlinkOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactlinkOut_UEBACodec } from './artifact-service/artifactlink/out';
import { Err as ArtifactserviceArtifactlistErr, Err_JsonCodec as ArtifactserviceArtifactlistErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactlistErr_UEBACodec } from './artifact-service/artifactlist/err';
import { In as ArtifactserviceArtifactlistIn, In_JsonCodec as ArtifactserviceArtifactlistIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactlistIn_UEBACodec } from './artifact-service/artifactlist/in';
import { Out as ArtifactserviceArtifactlistOut, Out_JsonCodec as ArtifactserviceArtifactlistOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactlistOut_UEBACodec } from './artifact-service/artifactlist/out';
import { Err as ArtifactserviceArtifactreadErr, Err_JsonCodec as ArtifactserviceArtifactreadErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactreadErr_UEBACodec } from './artifact-service/artifactread/err';
import { In as ArtifactserviceArtifactreadIn, In_JsonCodec as ArtifactserviceArtifactreadIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactreadIn_UEBACodec } from './artifact-service/artifactread/in';
import { Out as ArtifactserviceArtifactreadOut, Out_JsonCodec as ArtifactserviceArtifactreadOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactreadOut_UEBACodec } from './artifact-service/artifactread/out';
import { Err as ArtifactserviceArtifactremoveErr, Err_JsonCodec as ArtifactserviceArtifactremoveErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactremoveErr_UEBACodec } from './artifact-service/artifactremove/err';
import { In as ArtifactserviceArtifactremoveIn, In_JsonCodec as ArtifactserviceArtifactremoveIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactremoveIn_UEBACodec } from './artifact-service/artifactremove/in';
import { Out as ArtifactserviceArtifactremoveOut, Out_JsonCodec as ArtifactserviceArtifactremoveOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactremoveOut_UEBACodec } from './artifact-service/artifactremove/out';
import { Err as ArtifactserviceArtifactshowErr, Err_JsonCodec as ArtifactserviceArtifactshowErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactshowErr_UEBACodec } from './artifact-service/artifactshow/err';
import { In as ArtifactserviceArtifactshowIn, In_JsonCodec as ArtifactserviceArtifactshowIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactshowIn_UEBACodec } from './artifact-service/artifactshow/in';
import { Out as ArtifactserviceArtifactshowOut, Out_JsonCodec as ArtifactserviceArtifactshowOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactshowOut_UEBACodec } from './artifact-service/artifactshow/out';
import { Err as ArtifactserviceArtifactupdateErr, Err_JsonCodec as ArtifactserviceArtifactupdateErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactupdateErr_UEBACodec } from './artifact-service/artifactupdate/err';
import { In as ArtifactserviceArtifactupdateIn, In_JsonCodec as ArtifactserviceArtifactupdateIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactupdateIn_UEBACodec } from './artifact-service/artifactupdate/in';
import { Out as ArtifactserviceArtifactupdateOut, Out_JsonCodec as ArtifactserviceArtifactupdateOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactupdateOut_UEBACodec } from './artifact-service/artifactupdate/out';
import { Err as ArtifactserviceArtifactuploadbeginErr, Err_JsonCodec as ArtifactserviceArtifactuploadbeginErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactuploadbeginErr_UEBACodec } from './artifact-service/artifactuploadbegin/err';
import { In as ArtifactserviceArtifactuploadbeginIn, In_JsonCodec as ArtifactserviceArtifactuploadbeginIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactuploadbeginIn_UEBACodec } from './artifact-service/artifactuploadbegin/in';
import { Out as ArtifactserviceArtifactuploadbeginOut, Out_JsonCodec as ArtifactserviceArtifactuploadbeginOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactuploadbeginOut_UEBACodec } from './artifact-service/artifactuploadbegin/out';
import { Err as ArtifactserviceArtifactuploadchunkErr, Err_JsonCodec as ArtifactserviceArtifactuploadchunkErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactuploadchunkErr_UEBACodec } from './artifact-service/artifactuploadchunk/err';
import { In as ArtifactserviceArtifactuploadchunkIn, In_JsonCodec as ArtifactserviceArtifactuploadchunkIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactuploadchunkIn_UEBACodec } from './artifact-service/artifactuploadchunk/in';
import { Out as ArtifactserviceArtifactuploadchunkOut, Out_JsonCodec as ArtifactserviceArtifactuploadchunkOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactuploadchunkOut_UEBACodec } from './artifact-service/artifactuploadchunk/out';
import { Err as ArtifactserviceArtifactuploadfinishErr, Err_JsonCodec as ArtifactserviceArtifactuploadfinishErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactuploadfinishErr_UEBACodec } from './artifact-service/artifactuploadfinish/err';
import { In as ArtifactserviceArtifactuploadfinishIn, In_JsonCodec as ArtifactserviceArtifactuploadfinishIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactuploadfinishIn_UEBACodec } from './artifact-service/artifactuploadfinish/in';
import { Out as ArtifactserviceArtifactuploadfinishOut, Out_JsonCodec as ArtifactserviceArtifactuploadfinishOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactuploadfinishOut_UEBACodec } from './artifact-service/artifactuploadfinish/out';
import { Err as ArtifactserviceArtifactuploadstatusErr, Err_JsonCodec as ArtifactserviceArtifactuploadstatusErr_JsonCodec, Err_UEBACodec as ArtifactserviceArtifactuploadstatusErr_UEBACodec } from './artifact-service/artifactuploadstatus/err';
import { In as ArtifactserviceArtifactuploadstatusIn, In_JsonCodec as ArtifactserviceArtifactuploadstatusIn_JsonCodec, In_UEBACodec as ArtifactserviceArtifactuploadstatusIn_UEBACodec } from './artifact-service/artifactuploadstatus/in';
import { Out as ArtifactserviceArtifactuploadstatusOut, Out_JsonCodec as ArtifactserviceArtifactuploadstatusOut_JsonCodec, Out_UEBACodec as ArtifactserviceArtifactuploadstatusOut_UEBACodec } from './artifact-service/artifactuploadstatus/out';
import { Err as DecisionserviceTaskanswerErr, Err_JsonCodec as DecisionserviceTaskanswerErr_JsonCodec, Err_UEBACodec as DecisionserviceTaskanswerErr_UEBACodec } from './decision-service/taskanswer/err';
import { In as DecisionserviceTaskanswerIn, In_JsonCodec as DecisionserviceTaskanswerIn_JsonCodec, In_UEBACodec as DecisionserviceTaskanswerIn_UEBACodec } from './decision-service/taskanswer/in';
import { Out as DecisionserviceTaskanswerOut, Out_JsonCodec as DecisionserviceTaskanswerOut_JsonCodec, Out_UEBACodec as DecisionserviceTaskanswerOut_UEBACodec } from './decision-service/taskanswer/out';
import { Err as DecisionserviceTaskdecisionsErr, Err_JsonCodec as DecisionserviceTaskdecisionsErr_JsonCodec, Err_UEBACodec as DecisionserviceTaskdecisionsErr_UEBACodec } from './decision-service/taskdecisions/err';
import { In as DecisionserviceTaskdecisionsIn, In_JsonCodec as DecisionserviceTaskdecisionsIn_JsonCodec, In_UEBACodec as DecisionserviceTaskdecisionsIn_UEBACodec } from './decision-service/taskdecisions/in';
import { Out as DecisionserviceTaskdecisionsOut, Out_JsonCodec as DecisionserviceTaskdecisionsOut_JsonCodec, Out_UEBACodec as DecisionserviceTaskdecisionsOut_UEBACodec } from './decision-service/taskdecisions/out';
import { Err as FlowserviceFlowawaitErr, Err_JsonCodec as FlowserviceFlowawaitErr_JsonCodec, Err_UEBACodec as FlowserviceFlowawaitErr_UEBACodec } from './flow-service/flowawait/err';
import { In as FlowserviceFlowawaitIn, In_JsonCodec as FlowserviceFlowawaitIn_JsonCodec, In_UEBACodec as FlowserviceFlowawaitIn_UEBACodec } from './flow-service/flowawait/in';
import { Out as FlowserviceFlowawaitOut, Out_JsonCodec as FlowserviceFlowawaitOut_JsonCodec, Out_UEBACodec as FlowserviceFlowawaitOut_UEBACodec } from './flow-service/flowawait/out';
import { Err as FlowserviceFlowbudgetadoptErr, Err_JsonCodec as FlowserviceFlowbudgetadoptErr_JsonCodec, Err_UEBACodec as FlowserviceFlowbudgetadoptErr_UEBACodec } from './flow-service/flowbudgetadopt/err';
import { In as FlowserviceFlowbudgetadoptIn, In_JsonCodec as FlowserviceFlowbudgetadoptIn_JsonCodec, In_UEBACodec as FlowserviceFlowbudgetadoptIn_UEBACodec } from './flow-service/flowbudgetadopt/in';
import { Out as FlowserviceFlowbudgetadoptOut, Out_JsonCodec as FlowserviceFlowbudgetadoptOut_JsonCodec, Out_UEBACodec as FlowserviceFlowbudgetadoptOut_UEBACodec } from './flow-service/flowbudgetadopt/out';
import { Err as FlowserviceFlowcloseErr, Err_JsonCodec as FlowserviceFlowcloseErr_JsonCodec, Err_UEBACodec as FlowserviceFlowcloseErr_UEBACodec } from './flow-service/flowclose/err';
import { In as FlowserviceFlowcloseIn, In_JsonCodec as FlowserviceFlowcloseIn_JsonCodec, In_UEBACodec as FlowserviceFlowcloseIn_UEBACodec } from './flow-service/flowclose/in';
import { Out as FlowserviceFlowcloseOut, Out_JsonCodec as FlowserviceFlowcloseOut_JsonCodec, Out_UEBACodec as FlowserviceFlowcloseOut_UEBACodec } from './flow-service/flowclose/out';
import { Err as FlowserviceFlowlistErr, Err_JsonCodec as FlowserviceFlowlistErr_JsonCodec, Err_UEBACodec as FlowserviceFlowlistErr_UEBACodec } from './flow-service/flowlist/err';
import { In as FlowserviceFlowlistIn, In_JsonCodec as FlowserviceFlowlistIn_JsonCodec, In_UEBACodec as FlowserviceFlowlistIn_UEBACodec } from './flow-service/flowlist/in';
import { Out as FlowserviceFlowlistOut, Out_JsonCodec as FlowserviceFlowlistOut_JsonCodec, Out_UEBACodec as FlowserviceFlowlistOut_UEBACodec } from './flow-service/flowlist/out';
import { Err as FlowserviceFlowpassadvanceErr, Err_JsonCodec as FlowserviceFlowpassadvanceErr_JsonCodec, Err_UEBACodec as FlowserviceFlowpassadvanceErr_UEBACodec } from './flow-service/flowpassadvance/err';
import { In as FlowserviceFlowpassadvanceIn, In_JsonCodec as FlowserviceFlowpassadvanceIn_JsonCodec, In_UEBACodec as FlowserviceFlowpassadvanceIn_UEBACodec } from './flow-service/flowpassadvance/in';
import { Out as FlowserviceFlowpassadvanceOut, Out_JsonCodec as FlowserviceFlowpassadvanceOut_JsonCodec, Out_UEBACodec as FlowserviceFlowpassadvanceOut_UEBACodec } from './flow-service/flowpassadvance/out';
import { Err as FlowserviceFlowpassassertidleErr, Err_JsonCodec as FlowserviceFlowpassassertidleErr_JsonCodec, Err_UEBACodec as FlowserviceFlowpassassertidleErr_UEBACodec } from './flow-service/flowpassassertidle/err';
import { In as FlowserviceFlowpassassertidleIn, In_JsonCodec as FlowserviceFlowpassassertidleIn_JsonCodec, In_UEBACodec as FlowserviceFlowpassassertidleIn_UEBACodec } from './flow-service/flowpassassertidle/in';
import { Out as FlowserviceFlowpassassertidleOut, Out_JsonCodec as FlowserviceFlowpassassertidleOut_JsonCodec, Out_UEBACodec as FlowserviceFlowpassassertidleOut_UEBACodec } from './flow-service/flowpassassertidle/out';
import { Err as FlowserviceFlowpassfinishErr, Err_JsonCodec as FlowserviceFlowpassfinishErr_JsonCodec, Err_UEBACodec as FlowserviceFlowpassfinishErr_UEBACodec } from './flow-service/flowpassfinish/err';
import { In as FlowserviceFlowpassfinishIn, In_JsonCodec as FlowserviceFlowpassfinishIn_JsonCodec, In_UEBACodec as FlowserviceFlowpassfinishIn_UEBACodec } from './flow-service/flowpassfinish/in';
import { Out as FlowserviceFlowpassfinishOut, Out_JsonCodec as FlowserviceFlowpassfinishOut_JsonCodec, Out_UEBACodec as FlowserviceFlowpassfinishOut_UEBACodec } from './flow-service/flowpassfinish/out';
import { Err as FlowserviceFlowpassreserveErr, Err_JsonCodec as FlowserviceFlowpassreserveErr_JsonCodec, Err_UEBACodec as FlowserviceFlowpassreserveErr_UEBACodec } from './flow-service/flowpassreserve/err';
import { In as FlowserviceFlowpassreserveIn, In_JsonCodec as FlowserviceFlowpassreserveIn_JsonCodec, In_UEBACodec as FlowserviceFlowpassreserveIn_UEBACodec } from './flow-service/flowpassreserve/in';
import { Out as FlowserviceFlowpassreserveOut, Out_JsonCodec as FlowserviceFlowpassreserveOut_JsonCodec, Out_UEBACodec as FlowserviceFlowpassreserveOut_UEBACodec } from './flow-service/flowpassreserve/out';
import { Err as FlowserviceFlowpauseErr, Err_JsonCodec as FlowserviceFlowpauseErr_JsonCodec, Err_UEBACodec as FlowserviceFlowpauseErr_UEBACodec } from './flow-service/flowpause/err';
import { In as FlowserviceFlowpauseIn, In_JsonCodec as FlowserviceFlowpauseIn_JsonCodec, In_UEBACodec as FlowserviceFlowpauseIn_UEBACodec } from './flow-service/flowpause/in';
import { Out as FlowserviceFlowpauseOut, Out_JsonCodec as FlowserviceFlowpauseOut_JsonCodec, Out_UEBACodec as FlowserviceFlowpauseOut_UEBACodec } from './flow-service/flowpause/out';
import { Err as FlowserviceFlowresumeErr, Err_JsonCodec as FlowserviceFlowresumeErr_JsonCodec, Err_UEBACodec as FlowserviceFlowresumeErr_UEBACodec } from './flow-service/flowresume/err';
import { In as FlowserviceFlowresumeIn, In_JsonCodec as FlowserviceFlowresumeIn_JsonCodec, In_UEBACodec as FlowserviceFlowresumeIn_UEBACodec } from './flow-service/flowresume/in';
import { Out as FlowserviceFlowresumeOut, Out_JsonCodec as FlowserviceFlowresumeOut_JsonCodec, Out_UEBACodec as FlowserviceFlowresumeOut_UEBACodec } from './flow-service/flowresume/out';
import { Err as FlowserviceFlowstartErr, Err_JsonCodec as FlowserviceFlowstartErr_JsonCodec, Err_UEBACodec as FlowserviceFlowstartErr_UEBACodec } from './flow-service/flowstart/err';
import { In as FlowserviceFlowstartIn, In_JsonCodec as FlowserviceFlowstartIn_JsonCodec, In_UEBACodec as FlowserviceFlowstartIn_UEBACodec } from './flow-service/flowstart/in';
import { Out as FlowserviceFlowstartOut, Out_JsonCodec as FlowserviceFlowstartOut_JsonCodec, Out_UEBACodec as FlowserviceFlowstartOut_UEBACodec } from './flow-service/flowstart/out';
import { Err as FlowserviceFlowstartpassErr, Err_JsonCodec as FlowserviceFlowstartpassErr_JsonCodec, Err_UEBACodec as FlowserviceFlowstartpassErr_UEBACodec } from './flow-service/flowstartpass/err';
import { In as FlowserviceFlowstartpassIn, In_JsonCodec as FlowserviceFlowstartpassIn_JsonCodec, In_UEBACodec as FlowserviceFlowstartpassIn_UEBACodec } from './flow-service/flowstartpass/in';
import { Out as FlowserviceFlowstartpassOut, Out_JsonCodec as FlowserviceFlowstartpassOut_JsonCodec, Out_UEBACodec as FlowserviceFlowstartpassOut_UEBACodec } from './flow-service/flowstartpass/out';
import { Err as FlowserviceFlowstatusErr, Err_JsonCodec as FlowserviceFlowstatusErr_JsonCodec, Err_UEBACodec as FlowserviceFlowstatusErr_UEBACodec } from './flow-service/flowstatus/err';
import { In as FlowserviceFlowstatusIn, In_JsonCodec as FlowserviceFlowstatusIn_JsonCodec, In_UEBACodec as FlowserviceFlowstatusIn_UEBACodec } from './flow-service/flowstatus/in';
import { Out as FlowserviceFlowstatusOut, Out_JsonCodec as FlowserviceFlowstatusOut_JsonCodec, Out_UEBACodec as FlowserviceFlowstatusOut_UEBACodec } from './flow-service/flowstatus/out';
import { Err as ProjectserviceProjectaddErr, Err_JsonCodec as ProjectserviceProjectaddErr_JsonCodec, Err_UEBACodec as ProjectserviceProjectaddErr_UEBACodec } from './project-service/projectadd/err';
import { In as ProjectserviceProjectaddIn, In_JsonCodec as ProjectserviceProjectaddIn_JsonCodec, In_UEBACodec as ProjectserviceProjectaddIn_UEBACodec } from './project-service/projectadd/in';
import { Out as ProjectserviceProjectaddOut, Out_JsonCodec as ProjectserviceProjectaddOut_JsonCodec, Out_UEBACodec as ProjectserviceProjectaddOut_UEBACodec } from './project-service/projectadd/out';
import { Err as ProjectserviceProjectlistErr, Err_JsonCodec as ProjectserviceProjectlistErr_JsonCodec, Err_UEBACodec as ProjectserviceProjectlistErr_UEBACodec } from './project-service/projectlist/err';
import { In as ProjectserviceProjectlistIn, In_JsonCodec as ProjectserviceProjectlistIn_JsonCodec, In_UEBACodec as ProjectserviceProjectlistIn_UEBACodec } from './project-service/projectlist/in';
import { Out as ProjectserviceProjectlistOut, Out_JsonCodec as ProjectserviceProjectlistOut_JsonCodec, Out_UEBACodec as ProjectserviceProjectlistOut_UEBACodec } from './project-service/projectlist/out';
import { Err as ProjectserviceProjectremoveErr, Err_JsonCodec as ProjectserviceProjectremoveErr_JsonCodec, Err_UEBACodec as ProjectserviceProjectremoveErr_UEBACodec } from './project-service/projectremove/err';
import { In as ProjectserviceProjectremoveIn, In_JsonCodec as ProjectserviceProjectremoveIn_JsonCodec, In_UEBACodec as ProjectserviceProjectremoveIn_UEBACodec } from './project-service/projectremove/in';
import { Out as ProjectserviceProjectremoveOut, Out_JsonCodec as ProjectserviceProjectremoveOut_JsonCodec, Out_UEBACodec as ProjectserviceProjectremoveOut_UEBACodec } from './project-service/projectremove/out';
import { Err as ProjectserviceProjectresolveErr, Err_JsonCodec as ProjectserviceProjectresolveErr_JsonCodec, Err_UEBACodec as ProjectserviceProjectresolveErr_UEBACodec } from './project-service/projectresolve/err';
import { In as ProjectserviceProjectresolveIn, In_JsonCodec as ProjectserviceProjectresolveIn_JsonCodec, In_UEBACodec as ProjectserviceProjectresolveIn_UEBACodec } from './project-service/projectresolve/in';
import { Out as ProjectserviceProjectresolveOut, Out_JsonCodec as ProjectserviceProjectresolveOut_JsonCodec, Out_UEBACodec as ProjectserviceProjectresolveOut_UEBACodec } from './project-service/projectresolve/out';
import { Err as ProjectserviceProjectstatusErr, Err_JsonCodec as ProjectserviceProjectstatusErr_JsonCodec, Err_UEBACodec as ProjectserviceProjectstatusErr_UEBACodec } from './project-service/projectstatus/err';
import { In as ProjectserviceProjectstatusIn, In_JsonCodec as ProjectserviceProjectstatusIn_JsonCodec, In_UEBACodec as ProjectserviceProjectstatusIn_UEBACodec } from './project-service/projectstatus/in';
import { Out as ProjectserviceProjectstatusOut, Out_JsonCodec as ProjectserviceProjectstatusOut_JsonCodec, Out_UEBACodec as ProjectserviceProjectstatusOut_UEBACodec } from './project-service/projectstatus/out';
import { Err as SearchserviceSearchqueryErr, Err_JsonCodec as SearchserviceSearchqueryErr_JsonCodec, Err_UEBACodec as SearchserviceSearchqueryErr_UEBACodec } from './search-service/searchquery/err';
import { In as SearchserviceSearchqueryIn, In_JsonCodec as SearchserviceSearchqueryIn_JsonCodec, In_UEBACodec as SearchserviceSearchqueryIn_UEBACodec } from './search-service/searchquery/in';
import { Out as SearchserviceSearchqueryOut, Out_JsonCodec as SearchserviceSearchqueryOut_JsonCodec, Out_UEBACodec as SearchserviceSearchqueryOut_UEBACodec } from './search-service/searchquery/out';
import { Err as SearchserviceSearchreadErr, Err_JsonCodec as SearchserviceSearchreadErr_JsonCodec, Err_UEBACodec as SearchserviceSearchreadErr_UEBACodec } from './search-service/searchread/err';
import { In as SearchserviceSearchreadIn, In_JsonCodec as SearchserviceSearchreadIn_JsonCodec, In_UEBACodec as SearchserviceSearchreadIn_UEBACodec } from './search-service/searchread/in';
import { Out as SearchserviceSearchreadOut, Out_JsonCodec as SearchserviceSearchreadOut_JsonCodec, Out_UEBACodec as SearchserviceSearchreadOut_UEBACodec } from './search-service/searchread/out';
import { Err as StatusserviceGetversioninfoErr, Err_JsonCodec as StatusserviceGetversioninfoErr_JsonCodec, Err_UEBACodec as StatusserviceGetversioninfoErr_UEBACodec } from './status-service/getversioninfo/err';
import { In as StatusserviceGetversioninfoIn, In_JsonCodec as StatusserviceGetversioninfoIn_JsonCodec, In_UEBACodec as StatusserviceGetversioninfoIn_UEBACodec } from './status-service/getversioninfo/in';
import { Out as StatusserviceGetversioninfoOut, Out_JsonCodec as StatusserviceGetversioninfoOut_JsonCodec, Out_UEBACodec as StatusserviceGetversioninfoOut_UEBACodec } from './status-service/getversioninfo/out';
import { Err as StatusserviceSettingsErr, Err_JsonCodec as StatusserviceSettingsErr_JsonCodec, Err_UEBACodec as StatusserviceSettingsErr_UEBACodec } from './status-service/settings/err';
import { In as StatusserviceSettingsIn, In_JsonCodec as StatusserviceSettingsIn_JsonCodec, In_UEBACodec as StatusserviceSettingsIn_UEBACodec } from './status-service/settings/in';
import { Out as StatusserviceSettingsOut, Out_JsonCodec as StatusserviceSettingsOut_JsonCodec, Out_UEBACodec as StatusserviceSettingsOut_UEBACodec } from './status-service/settings/out';
import { Err as StatusserviceStreamsErr, Err_JsonCodec as StatusserviceStreamsErr_JsonCodec, Err_UEBACodec as StatusserviceStreamsErr_UEBACodec } from './status-service/streams/err';
import { In as StatusserviceStreamsIn, In_JsonCodec as StatusserviceStreamsIn_JsonCodec, In_UEBACodec as StatusserviceStreamsIn_UEBACodec } from './status-service/streams/in';
import { Out as StatusserviceStreamsOut, Out_JsonCodec as StatusserviceStreamsOut_JsonCodec, Out_UEBACodec as StatusserviceStreamsOut_UEBACodec } from './status-service/streams/out';
import { Err as TaskserviceTaskaddErr, Err_JsonCodec as TaskserviceTaskaddErr_JsonCodec, Err_UEBACodec as TaskserviceTaskaddErr_UEBACodec } from './task-service/taskadd/err';
import { In as TaskserviceTaskaddIn, In_JsonCodec as TaskserviceTaskaddIn_JsonCodec, In_UEBACodec as TaskserviceTaskaddIn_UEBACodec } from './task-service/taskadd/in';
import { Out as TaskserviceTaskaddOut, Out_JsonCodec as TaskserviceTaskaddOut_JsonCodec, Out_UEBACodec as TaskserviceTaskaddOut_UEBACodec } from './task-service/taskadd/out';
import { Err as TaskserviceTaskarchiveErr, Err_JsonCodec as TaskserviceTaskarchiveErr_JsonCodec, Err_UEBACodec as TaskserviceTaskarchiveErr_UEBACodec } from './task-service/taskarchive/err';
import { In as TaskserviceTaskarchiveIn, In_JsonCodec as TaskserviceTaskarchiveIn_JsonCodec, In_UEBACodec as TaskserviceTaskarchiveIn_UEBACodec } from './task-service/taskarchive/in';
import { Out as TaskserviceTaskarchiveOut, Out_JsonCodec as TaskserviceTaskarchiveOut_JsonCodec, Out_UEBACodec as TaskserviceTaskarchiveOut_UEBACodec } from './task-service/taskarchive/out';
import { Err as TaskserviceTaskcontextErr, Err_JsonCodec as TaskserviceTaskcontextErr_JsonCodec, Err_UEBACodec as TaskserviceTaskcontextErr_UEBACodec } from './task-service/taskcontext/err';
import { In as TaskserviceTaskcontextIn, In_JsonCodec as TaskserviceTaskcontextIn_JsonCodec, In_UEBACodec as TaskserviceTaskcontextIn_UEBACodec } from './task-service/taskcontext/in';
import { Out as TaskserviceTaskcontextOut, Out_JsonCodec as TaskserviceTaskcontextOut_JsonCodec, Out_UEBACodec as TaskserviceTaskcontextOut_UEBACodec } from './task-service/taskcontext/out';
import { Err as TaskserviceTaskdeleteErr, Err_JsonCodec as TaskserviceTaskdeleteErr_JsonCodec, Err_UEBACodec as TaskserviceTaskdeleteErr_UEBACodec } from './task-service/taskdelete/err';
import { In as TaskserviceTaskdeleteIn, In_JsonCodec as TaskserviceTaskdeleteIn_JsonCodec, In_UEBACodec as TaskserviceTaskdeleteIn_UEBACodec } from './task-service/taskdelete/in';
import { Out as TaskserviceTaskdeleteOut, Out_JsonCodec as TaskserviceTaskdeleteOut_JsonCodec, Out_UEBACodec as TaskserviceTaskdeleteOut_UEBACodec } from './task-service/taskdelete/out';
import { Err as TaskserviceTaskhistoryErr, Err_JsonCodec as TaskserviceTaskhistoryErr_JsonCodec, Err_UEBACodec as TaskserviceTaskhistoryErr_UEBACodec } from './task-service/taskhistory/err';
import { In as TaskserviceTaskhistoryIn, In_JsonCodec as TaskserviceTaskhistoryIn_JsonCodec, In_UEBACodec as TaskserviceTaskhistoryIn_UEBACodec } from './task-service/taskhistory/in';
import { Out as TaskserviceTaskhistoryOut, Out_JsonCodec as TaskserviceTaskhistoryOut_JsonCodec, Out_UEBACodec as TaskserviceTaskhistoryOut_UEBACodec } from './task-service/taskhistory/out';
import { Err as TaskserviceTasklinkErr, Err_JsonCodec as TaskserviceTasklinkErr_JsonCodec, Err_UEBACodec as TaskserviceTasklinkErr_UEBACodec } from './task-service/tasklink/err';
import { In as TaskserviceTasklinkIn, In_JsonCodec as TaskserviceTasklinkIn_JsonCodec, In_UEBACodec as TaskserviceTasklinkIn_UEBACodec } from './task-service/tasklink/in';
import { Out as TaskserviceTasklinkOut, Out_JsonCodec as TaskserviceTasklinkOut_JsonCodec, Out_UEBACodec as TaskserviceTasklinkOut_UEBACodec } from './task-service/tasklink/out';
import { Err as TaskserviceTasklinksErr, Err_JsonCodec as TaskserviceTasklinksErr_JsonCodec, Err_UEBACodec as TaskserviceTasklinksErr_UEBACodec } from './task-service/tasklinks/err';
import { In as TaskserviceTasklinksIn, In_JsonCodec as TaskserviceTasklinksIn_JsonCodec, In_UEBACodec as TaskserviceTasklinksIn_UEBACodec } from './task-service/tasklinks/in';
import { Out as TaskserviceTasklinksOut, Out_JsonCodec as TaskserviceTasklinksOut_JsonCodec, Out_UEBACodec as TaskserviceTasklinksOut_UEBACodec } from './task-service/tasklinks/out';
import { Err as TaskserviceTasklistErr, Err_JsonCodec as TaskserviceTasklistErr_JsonCodec, Err_UEBACodec as TaskserviceTasklistErr_UEBACodec } from './task-service/tasklist/err';
import { In as TaskserviceTasklistIn, In_JsonCodec as TaskserviceTasklistIn_JsonCodec, In_UEBACodec as TaskserviceTasklistIn_UEBACodec } from './task-service/tasklist/in';
import { Out as TaskserviceTasklistOut, Out_JsonCodec as TaskserviceTasklistOut_JsonCodec, Out_UEBACodec as TaskserviceTasklistOut_UEBACodec } from './task-service/tasklist/out';
import { Err as TaskserviceTasklogErr, Err_JsonCodec as TaskserviceTasklogErr_JsonCodec, Err_UEBACodec as TaskserviceTasklogErr_UEBACodec } from './task-service/tasklog/err';
import { In as TaskserviceTasklogIn, In_JsonCodec as TaskserviceTasklogIn_JsonCodec, In_UEBACodec as TaskserviceTasklogIn_UEBACodec } from './task-service/tasklog/in';
import { Out as TaskserviceTasklogOut, Out_JsonCodec as TaskserviceTasklogOut_JsonCodec, Out_UEBACodec as TaskserviceTasklogOut_UEBACodec } from './task-service/tasklog/out';
import { Err as TaskserviceTaskmoveErr, Err_JsonCodec as TaskserviceTaskmoveErr_JsonCodec, Err_UEBACodec as TaskserviceTaskmoveErr_UEBACodec } from './task-service/taskmove/err';
import { In as TaskserviceTaskmoveIn, In_JsonCodec as TaskserviceTaskmoveIn_JsonCodec, In_UEBACodec as TaskserviceTaskmoveIn_UEBACodec } from './task-service/taskmove/in';
import { Out as TaskserviceTaskmoveOut, Out_JsonCodec as TaskserviceTaskmoveOut_JsonCodec, Out_UEBACodec as TaskserviceTaskmoveOut_UEBACodec } from './task-service/taskmove/out';
import { Err as TaskserviceTasknoteErr, Err_JsonCodec as TaskserviceTasknoteErr_JsonCodec, Err_UEBACodec as TaskserviceTasknoteErr_UEBACodec } from './task-service/tasknote/err';
import { In as TaskserviceTasknoteIn, In_JsonCodec as TaskserviceTasknoteIn_JsonCodec, In_UEBACodec as TaskserviceTasknoteIn_UEBACodec } from './task-service/tasknote/in';
import { Out as TaskserviceTasknoteOut, Out_JsonCodec as TaskserviceTasknoteOut_JsonCodec, Out_UEBACodec as TaskserviceTasknoteOut_UEBACodec } from './task-service/tasknote/out';
import { Err as TaskserviceTaskprojectsErr, Err_JsonCodec as TaskserviceTaskprojectsErr_JsonCodec, Err_UEBACodec as TaskserviceTaskprojectsErr_UEBACodec } from './task-service/taskprojects/err';
import { In as TaskserviceTaskprojectsIn, In_JsonCodec as TaskserviceTaskprojectsIn_JsonCodec, In_UEBACodec as TaskserviceTaskprojectsIn_UEBACodec } from './task-service/taskprojects/in';
import { Out as TaskserviceTaskprojectsOut, Out_JsonCodec as TaskserviceTaskprojectsOut_JsonCodec, Out_UEBACodec as TaskserviceTaskprojectsOut_UEBACodec } from './task-service/taskprojects/out';
import { Err as TaskserviceTaskreadErr, Err_JsonCodec as TaskserviceTaskreadErr_JsonCodec, Err_UEBACodec as TaskserviceTaskreadErr_UEBACodec } from './task-service/taskread/err';
import { In as TaskserviceTaskreadIn, In_JsonCodec as TaskserviceTaskreadIn_JsonCodec, In_UEBACodec as TaskserviceTaskreadIn_UEBACodec } from './task-service/taskread/in';
import { Out as TaskserviceTaskreadOut, Out_JsonCodec as TaskserviceTaskreadOut_JsonCodec, Out_UEBACodec as TaskserviceTaskreadOut_UEBACodec } from './task-service/taskread/out';
import { Err as TaskserviceTaskreopenErr, Err_JsonCodec as TaskserviceTaskreopenErr_JsonCodec, Err_UEBACodec as TaskserviceTaskreopenErr_UEBACodec } from './task-service/taskreopen/err';
import { In as TaskserviceTaskreopenIn, In_JsonCodec as TaskserviceTaskreopenIn_JsonCodec, In_UEBACodec as TaskserviceTaskreopenIn_UEBACodec } from './task-service/taskreopen/in';
import { Out as TaskserviceTaskreopenOut, Out_JsonCodec as TaskserviceTaskreopenOut_JsonCodec, Out_UEBACodec as TaskserviceTaskreopenOut_UEBACodec } from './task-service/taskreopen/out';
import { Err as TaskserviceTaskshowErr, Err_JsonCodec as TaskserviceTaskshowErr_JsonCodec, Err_UEBACodec as TaskserviceTaskshowErr_UEBACodec } from './task-service/taskshow/err';
import { In as TaskserviceTaskshowIn, In_JsonCodec as TaskserviceTaskshowIn_JsonCodec, In_UEBACodec as TaskserviceTaskshowIn_UEBACodec } from './task-service/taskshow/in';
import { Out as TaskserviceTaskshowOut, Out_JsonCodec as TaskserviceTaskshowOut_JsonCodec, Out_UEBACodec as TaskserviceTaskshowOut_UEBACodec } from './task-service/taskshow/out';
import { Err as TaskserviceTasktagsErr, Err_JsonCodec as TaskserviceTasktagsErr_JsonCodec, Err_UEBACodec as TaskserviceTasktagsErr_UEBACodec } from './task-service/tasktags/err';
import { In as TaskserviceTasktagsIn, In_JsonCodec as TaskserviceTasktagsIn_JsonCodec, In_UEBACodec as TaskserviceTasktagsIn_UEBACodec } from './task-service/tasktags/in';
import { Out as TaskserviceTasktagsOut, Out_JsonCodec as TaskserviceTasktagsOut_JsonCodec, Out_UEBACodec as TaskserviceTasktagsOut_UEBACodec } from './task-service/tasktags/out';
import { Err as TaskserviceTaskunlinkErr, Err_JsonCodec as TaskserviceTaskunlinkErr_JsonCodec, Err_UEBACodec as TaskserviceTaskunlinkErr_UEBACodec } from './task-service/taskunlink/err';
import { In as TaskserviceTaskunlinkIn, In_JsonCodec as TaskserviceTaskunlinkIn_JsonCodec, In_UEBACodec as TaskserviceTaskunlinkIn_UEBACodec } from './task-service/taskunlink/in';
import { Out as TaskserviceTaskunlinkOut, Out_JsonCodec as TaskserviceTaskunlinkOut_JsonCodec, Out_UEBACodec as TaskserviceTaskunlinkOut_UEBACodec } from './task-service/taskunlink/out';
import { Err as TaskserviceTaskupdateErr, Err_JsonCodec as TaskserviceTaskupdateErr_JsonCodec, Err_UEBACodec as TaskserviceTaskupdateErr_UEBACodec } from './task-service/taskupdate/err';
import { In as TaskserviceTaskupdateIn, In_JsonCodec as TaskserviceTaskupdateIn_JsonCodec, In_UEBACodec as TaskserviceTaskupdateIn_UEBACodec } from './task-service/taskupdate/in';
import { Out as TaskserviceTaskupdateOut, Out_JsonCodec as TaskserviceTaskupdateOut_JsonCodec, Out_UEBACodec as TaskserviceTaskupdateOut_UEBACodec } from './task-service/taskupdate/out';
import { Err as TaskserviceTaskupdatebulkErr, Err_JsonCodec as TaskserviceTaskupdatebulkErr_JsonCodec, Err_UEBACodec as TaskserviceTaskupdatebulkErr_UEBACodec } from './task-service/taskupdatebulk/err';
import { In as TaskserviceTaskupdatebulkIn, In_JsonCodec as TaskserviceTaskupdatebulkIn_JsonCodec, In_UEBACodec as TaskserviceTaskupdatebulkIn_UEBACodec } from './task-service/taskupdatebulk/in';
import { Out as TaskserviceTaskupdatebulkOut, Out_JsonCodec as TaskserviceTaskupdatebulkOut_JsonCodec, Out_UEBACodec as TaskserviceTaskupdatebulkOut_UEBACodec } from './task-service/taskupdatebulk/out';

class DomainOriApiV1_0_0JsonCodecs extends AbstractBaboonJsonCodecs {
    constructor() {
        super();
        this.register(Answer_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Answer_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArchiveInfo_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArchiveInfo_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Artifact_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Artifact_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactChange_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactChange_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactTarget_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactTarget_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactUpdate_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactUpdate_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactVersion_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactVersion_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(AttentionItem_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => AttentionItem_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Author_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Author_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(BranchCounts_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => BranchCounts_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Budget_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Budget_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(BudgetReceipt_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => BudgetReceipt_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextBlocker_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextBlocker_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextDecision_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextDecision_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextEvidence_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextEvidence_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextFinding_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextFinding_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextFlow_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextFlow_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextPass_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextPass_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ContextTask_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ContextTask_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Continuation_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Continuation_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Coverage_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Coverage_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DashboardCounts_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DashboardCounts_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DatabaseHeader_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DatabaseHeader_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionSummary_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionSummary_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Event_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Event_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(EventData_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => EventData_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Failure_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Failure_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FailureDetail_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FailureDetail_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Flow_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Flow_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowSummary_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowSummary_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Highlight_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Highlight_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(LinkPeer_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => LinkPeer_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ListedLink_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ListedLink_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(MoreAttention_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => MoreAttention_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Move_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Move_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(NotePreview_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => NotePreview_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(OpenPass_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => OpenPass_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(OptionPreview_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => OptionPreview_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(PassReference_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => PassReference_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(PendingDecision_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => PendingDecision_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(PreviousFlow_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => PreviousFlow_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectSummary_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectSummary_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ReviewGate_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ReviewGate_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchHit_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchHit_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TagCount_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TagCount_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskCounts_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskCounts_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskDetail_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskDetail_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskLink_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskLink_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskNote_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskNote_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskPatch_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskPatch_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskReceipt_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskReceipt_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskRef_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskRef_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskStatusChange_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskStatusChange_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskStatusHistory_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskStatusHistory_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskSummary_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskSummary_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskTarget_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskTarget_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TextChange_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TextChange_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(UnavailableProject_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => UnavailableProject_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(UnavailableSource_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => UnavailableSource_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(UploadStatusInfo_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => UploadStatusInfo_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(Wait_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => Wait_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceRecapErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceRecapErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceRecapIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceRecapIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceRecapOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceRecapOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceTimelineErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceTimelineErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceTimelineIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceTimelineIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ActivityserviceTimelineOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ActivityserviceTimelineOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactaddErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactaddErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactaddIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactaddIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactaddOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactaddOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactdeleteErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactdeleteIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactdeleteOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlinkErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlinkIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlinkOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlistErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlistErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlistIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlistIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactlistOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactlistOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactreadErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactreadErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactreadIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactreadIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactreadOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactreadOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactremoveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactremoveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactremoveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactshowErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactshowErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactshowIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactshowIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactshowOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactshowOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactupdateErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactupdateIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactupdateOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskanswerErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskanswerErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskanswerIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskanswerIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskanswerOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskanswerOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskdecisionsErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskdecisionsIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => DecisionserviceTaskdecisionsOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowawaitErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowawaitErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowawaitIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowawaitIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowawaitOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowawaitOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowbudgetadoptErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowbudgetadoptIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowbudgetadoptOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowcloseErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowcloseErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowcloseIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowcloseIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowcloseOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowcloseOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowlistErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowlistErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowlistIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowlistIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowlistOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowlistOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassadvanceErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassadvanceIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassadvanceOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassassertidleErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassassertidleIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassassertidleOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassfinishErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassfinishErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassfinishIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassfinishIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassfinishOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassfinishOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassreserveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassreserveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassreserveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassreserveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpassreserveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpassreserveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpauseErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpauseErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpauseIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpauseIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowpauseOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowpauseOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowresumeErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowresumeErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowresumeIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowresumeIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowresumeOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowresumeOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartpassErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartpassErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartpassIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartpassIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstartpassOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstartpassOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstatusErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstatusErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstatusIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstatusIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(FlowserviceFlowstatusOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => FlowserviceFlowstatusOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectaddErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectaddErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectaddIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectaddIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectaddOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectaddOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectlistErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectlistErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectlistIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectlistIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectlistOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectlistOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectremoveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectremoveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectremoveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectremoveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectremoveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectremoveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectresolveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectresolveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectresolveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectresolveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectresolveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectresolveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectstatusErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectstatusErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectstatusIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectstatusIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(ProjectserviceProjectstatusOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => ProjectserviceProjectstatusOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchqueryErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchqueryErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchqueryIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchqueryIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchqueryOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchqueryOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchreadErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchreadErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchreadIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchreadIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(SearchserviceSearchreadOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => SearchserviceSearchreadOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceGetversioninfoErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceGetversioninfoErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceGetversioninfoIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceGetversioninfoIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceGetversioninfoOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceGetversioninfoOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceSettingsErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceSettingsErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceSettingsIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceSettingsIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceSettingsOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceSettingsOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceStreamsErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceStreamsErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceStreamsIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceStreamsIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(StatusserviceStreamsOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => StatusserviceStreamsOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskaddErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskaddErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskaddIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskaddIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskaddOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskaddOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskarchiveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskarchiveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskarchiveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskarchiveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskarchiveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskarchiveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskcontextErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskcontextErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskcontextIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskcontextIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskcontextOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskcontextOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskdeleteErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskdeleteErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskdeleteIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskdeleteIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskdeleteOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskdeleteOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskhistoryErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskhistoryErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskhistoryIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskhistoryIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskhistoryOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskhistoryOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinkErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinkErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinkIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinkIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinkOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinkOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinksErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinksErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinksIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinksIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklinksOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklinksOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklistErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklistErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklistIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklistIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklistOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklistOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklogErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklogErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklogIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklogIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasklogOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasklogOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskmoveErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskmoveErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskmoveIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskmoveIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskmoveOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskmoveOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasknoteErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasknoteErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasknoteIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasknoteIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasknoteOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasknoteOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskprojectsErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskprojectsErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskprojectsIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskprojectsIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskprojectsOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskprojectsOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreadErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreadErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreadIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreadIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreadOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreadOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreopenErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreopenErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreopenIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreopenIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskreopenOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskreopenOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskshowErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskshowErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskshowIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskshowIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskshowOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskshowOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasktagsErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasktagsErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasktagsIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasktagsIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTasktagsOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTasktagsOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskunlinkErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskunlinkErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskunlinkIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskunlinkIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskunlinkOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskunlinkOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdateErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdateErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdateIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdateIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdateOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdateOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkErr_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdatebulkErr_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkIn_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdatebulkIn_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkOut_JsonCodec.BaboonTypeIdentifier, new Lazy<BaboonJsonCodec<unknown>>(() => TaskserviceTaskupdatebulkOut_JsonCodec.instance as unknown as BaboonJsonCodec<unknown>));
    }
}

class DomainOriApiV1_0_0UebaCodecs extends AbstractBaboonUebaCodecs {
    constructor() {
        super();
        this.register(Answer_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Answer_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArchiveInfo_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArchiveInfo_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Artifact_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Artifact_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactChange_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactChange_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactTarget_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactTarget_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactUpdate_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactUpdate_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactVersion_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactVersion_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(AttentionItem_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => AttentionItem_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Author_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Author_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(BranchCounts_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => BranchCounts_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Budget_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Budget_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(BudgetReceipt_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => BudgetReceipt_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextBlocker_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextBlocker_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextDecision_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextDecision_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextEvidence_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextEvidence_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextFinding_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextFinding_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextFlow_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextFlow_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextPass_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextPass_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ContextTask_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ContextTask_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Continuation_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Continuation_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Coverage_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Coverage_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DashboardCounts_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DashboardCounts_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DatabaseHeader_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DatabaseHeader_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionSummary_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionSummary_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Event_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Event_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(EventData_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => EventData_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Failure_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Failure_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FailureDetail_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FailureDetail_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Flow_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Flow_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowSummary_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowSummary_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Highlight_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Highlight_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(LinkPeer_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => LinkPeer_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ListedLink_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ListedLink_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(MoreAttention_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => MoreAttention_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Move_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Move_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(NotePreview_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => NotePreview_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(OpenPass_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => OpenPass_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(OptionPreview_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => OptionPreview_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(PassReference_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => PassReference_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(PendingDecision_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => PendingDecision_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(PreviousFlow_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => PreviousFlow_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectSummary_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectSummary_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ReviewGate_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ReviewGate_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchHit_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchHit_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TagCount_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TagCount_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskCounts_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskCounts_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskDetail_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskDetail_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskLink_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskLink_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskNote_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskNote_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskPatch_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskPatch_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskReceipt_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskReceipt_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskRef_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskRef_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskStatusChange_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskStatusChange_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskStatusHistory_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskStatusHistory_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskSummary_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskSummary_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskTarget_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskTarget_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TextChange_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TextChange_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(UnavailableProject_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => UnavailableProject_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(UnavailableSource_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => UnavailableSource_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(UploadStatusInfo_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => UploadStatusInfo_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(Wait_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => Wait_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceRecapErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceRecapErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceRecapIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceRecapIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceRecapOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceRecapOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceTimelineErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceTimelineErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceTimelineIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceTimelineIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ActivityserviceTimelineOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ActivityserviceTimelineOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactaddErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactaddErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactaddIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactaddIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactaddOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactaddOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactdeleteErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactdeleteIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactdeleteOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactdeleteOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlinkErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlinkIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlinkOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlinkOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlistErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlistErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlistIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlistIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactlistOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactlistOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactreadErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactreadErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactreadIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactreadIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactreadOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactreadOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactremoveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactremoveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactremoveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactremoveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactshowErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactshowErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactshowIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactshowIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactshowOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactshowOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactupdateErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactupdateIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactupdateOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactupdateOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadbeginOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadbeginOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadchunkOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadchunkOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadfinishOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadfinishOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ArtifactserviceArtifactuploadstatusOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ArtifactserviceArtifactuploadstatusOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskanswerErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskanswerErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskanswerIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskanswerIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskanswerOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskanswerOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskdecisionsErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskdecisionsIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(DecisionserviceTaskdecisionsOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => DecisionserviceTaskdecisionsOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowawaitErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowawaitErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowawaitIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowawaitIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowawaitOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowawaitOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowbudgetadoptErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowbudgetadoptIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowbudgetadoptOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowbudgetadoptOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowcloseErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowcloseErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowcloseIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowcloseIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowcloseOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowcloseOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowlistErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowlistErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowlistIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowlistIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowlistOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowlistOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassadvanceErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassadvanceIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassadvanceOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassadvanceOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassassertidleErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassassertidleIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassassertidleOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassassertidleOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassfinishErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassfinishErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassfinishIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassfinishIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassfinishOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassfinishOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassreserveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassreserveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassreserveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassreserveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpassreserveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpassreserveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpauseErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpauseErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpauseIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpauseIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowpauseOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowpauseOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowresumeErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowresumeErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowresumeIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowresumeIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowresumeOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowresumeOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartpassErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartpassErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartpassIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartpassIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstartpassOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstartpassOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstatusErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstatusErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstatusIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstatusIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(FlowserviceFlowstatusOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => FlowserviceFlowstatusOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectaddErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectaddErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectaddIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectaddIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectaddOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectaddOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectlistErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectlistErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectlistIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectlistIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectlistOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectlistOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectremoveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectremoveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectremoveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectremoveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectremoveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectremoveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectresolveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectresolveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectresolveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectresolveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectresolveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectresolveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectstatusErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectstatusErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectstatusIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectstatusIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(ProjectserviceProjectstatusOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => ProjectserviceProjectstatusOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchqueryErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchqueryErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchqueryIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchqueryIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchqueryOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchqueryOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchreadErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchreadErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchreadIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchreadIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(SearchserviceSearchreadOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => SearchserviceSearchreadOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceGetversioninfoErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceGetversioninfoErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceGetversioninfoIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceGetversioninfoIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceGetversioninfoOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceGetversioninfoOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceSettingsErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceSettingsErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceSettingsIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceSettingsIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceSettingsOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceSettingsOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceStreamsErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceStreamsErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceStreamsIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceStreamsIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(StatusserviceStreamsOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => StatusserviceStreamsOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskaddErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskaddErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskaddIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskaddIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskaddOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskaddOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskarchiveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskarchiveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskarchiveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskarchiveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskarchiveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskarchiveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskcontextErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskcontextErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskcontextIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskcontextIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskcontextOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskcontextOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskdeleteErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskdeleteErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskdeleteIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskdeleteIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskdeleteOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskdeleteOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskhistoryErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskhistoryErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskhistoryIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskhistoryIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskhistoryOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskhistoryOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinkErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinkErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinkIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinkIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinkOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinkOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinksErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinksErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinksIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinksIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklinksOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklinksOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklistErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklistErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklistIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklistIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklistOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklistOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklogErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklogErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklogIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklogIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasklogOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasklogOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskmoveErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskmoveErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskmoveIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskmoveIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskmoveOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskmoveOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasknoteErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasknoteErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasknoteIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasknoteIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasknoteOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasknoteOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskprojectsErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskprojectsErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskprojectsIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskprojectsIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskprojectsOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskprojectsOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreadErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreadErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreadIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreadIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreadOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreadOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreopenErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreopenErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreopenIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreopenIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskreopenOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskreopenOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskshowErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskshowErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskshowIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskshowIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskshowOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskshowOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasktagsErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasktagsErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasktagsIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasktagsIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTasktagsOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTasktagsOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskunlinkErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskunlinkErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskunlinkIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskunlinkIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskunlinkOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskunlinkOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdateErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdateErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdateIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdateIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdateOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdateOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkErr_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdatebulkErr_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkIn_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdatebulkIn_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
        this.register(TaskserviceTaskupdatebulkOut_UEBACodec.BaboonTypeIdentifier, new Lazy<BaboonBinCodec<unknown>>(() => TaskserviceTaskupdatebulkOut_UEBACodec.instance as unknown as BaboonBinCodec<unknown>));
    }
}

class DomainOriApiV1_0_0Conversions implements AbstractBaboonConversions {
    public versionsFrom(): string[] { return []; }
    public versionTo(): string { return '1.0.0'; }
}

class DomainOriApiV1_0_0Meta implements BaboonMeta {
    private static readonly SAME_IN: { readonly [typeId: string]: readonly string[] } = {
        "ori.api/:#ActivityService": ['1.0.0'],
        "ori.api/:#Answer": ['1.0.0'],
        "ori.api/:#ArchiveInfo": ['1.0.0'],
        "ori.api/:#Artifact": ['1.0.0'],
        "ori.api/:#ArtifactChange": ['1.0.0'],
        "ori.api/:#ArtifactService": ['1.0.0'],
        "ori.api/:#ArtifactTarget": ['1.0.0'],
        "ori.api/:#ArtifactUpdate": ['1.0.0'],
        "ori.api/:#ArtifactVersion": ['1.0.0'],
        "ori.api/:#AttentionItem": ['1.0.0'],
        "ori.api/:#Author": ['1.0.0'],
        "ori.api/:#BranchCounts": ['1.0.0'],
        "ori.api/:#Budget": ['1.0.0'],
        "ori.api/:#BudgetReceipt": ['1.0.0'],
        "ori.api/:#ContextBlocker": ['1.0.0'],
        "ori.api/:#ContextDecision": ['1.0.0'],
        "ori.api/:#ContextEvidence": ['1.0.0'],
        "ori.api/:#ContextFinding": ['1.0.0'],
        "ori.api/:#ContextFlow": ['1.0.0'],
        "ori.api/:#ContextPass": ['1.0.0'],
        "ori.api/:#ContextTask": ['1.0.0'],
        "ori.api/:#Continuation": ['1.0.0'],
        "ori.api/:#Coverage": ['1.0.0'],
        "ori.api/:#DashboardCounts": ['1.0.0'],
        "ori.api/:#DatabaseHeader": ['1.0.0'],
        "ori.api/:#DecisionService": ['1.0.0'],
        "ori.api/:#DecisionSummary": ['1.0.0'],
        "ori.api/:#Event": ['1.0.0'],
        "ori.api/:#EventData": ['1.0.0'],
        "ori.api/:#Failure": ['1.0.0'],
        "ori.api/:#FailureDetail": ['1.0.0'],
        "ori.api/:#Flow": ['1.0.0'],
        "ori.api/:#FlowService": ['1.0.0'],
        "ori.api/:#FlowSummary": ['1.0.0'],
        "ori.api/:#Highlight": ['1.0.0'],
        "ori.api/:#LinkPeer": ['1.0.0'],
        "ori.api/:#ListedLink": ['1.0.0'],
        "ori.api/:#MoreAttention": ['1.0.0'],
        "ori.api/:#Move": ['1.0.0'],
        "ori.api/:#NotePreview": ['1.0.0'],
        "ori.api/:#OpenPass": ['1.0.0'],
        "ori.api/:#OptionPreview": ['1.0.0'],
        "ori.api/:#PassReference": ['1.0.0'],
        "ori.api/:#PendingDecision": ['1.0.0'],
        "ori.api/:#PreviousFlow": ['1.0.0'],
        "ori.api/:#ProjectService": ['1.0.0'],
        "ori.api/:#ProjectSummary": ['1.0.0'],
        "ori.api/:#ReviewGate": ['1.0.0'],
        "ori.api/:#SearchHit": ['1.0.0'],
        "ori.api/:#SearchService": ['1.0.0'],
        "ori.api/:#StatusService": ['1.0.0'],
        "ori.api/:#TagCount": ['1.0.0'],
        "ori.api/:#TaskCounts": ['1.0.0'],
        "ori.api/:#TaskDetail": ['1.0.0'],
        "ori.api/:#TaskLink": ['1.0.0'],
        "ori.api/:#TaskNote": ['1.0.0'],
        "ori.api/:#TaskPatch": ['1.0.0'],
        "ori.api/:#TaskReceipt": ['1.0.0'],
        "ori.api/:#TaskRef": ['1.0.0'],
        "ori.api/:#TaskService": ['1.0.0'],
        "ori.api/:#TaskStatusChange": ['1.0.0'],
        "ori.api/:#TaskStatusHistory": ['1.0.0'],
        "ori.api/:#TaskSummary": ['1.0.0'],
        "ori.api/:#TaskTarget": ['1.0.0'],
        "ori.api/:#TextChange": ['1.0.0'],
        "ori.api/:#UnavailableProject": ['1.0.0'],
        "ori.api/:#UnavailableSource": ['1.0.0'],
        "ori.api/:#UploadStatusInfo": ['1.0.0'],
        "ori.api/:#Wait": ['1.0.0'],
        "ori.api/ActivityService/recap#err": ['1.0.0'],
        "ori.api/ActivityService/recap#in": ['1.0.0'],
        "ori.api/ActivityService/recap#out": ['1.0.0'],
        "ori.api/ActivityService/timeline#err": ['1.0.0'],
        "ori.api/ActivityService/timeline#in": ['1.0.0'],
        "ori.api/ActivityService/timeline#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactAdd#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactAdd#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactAdd#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactDelete#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactDelete#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactDelete#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactLink#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactLink#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactLink#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactList#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactList#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactList#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactRead#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactRead#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactRead#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactRemove#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactRemove#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactRemove#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactShow#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactShow#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactShow#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactUpdate#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactUpdate#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactUpdate#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadBegin#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadBegin#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadBegin#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadChunk#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadChunk#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadChunk#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadFinish#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadFinish#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadFinish#out": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadStatus#err": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadStatus#in": ['1.0.0'],
        "ori.api/ArtifactService/artifactUploadStatus#out": ['1.0.0'],
        "ori.api/DecisionService/taskAnswer#err": ['1.0.0'],
        "ori.api/DecisionService/taskAnswer#in": ['1.0.0'],
        "ori.api/DecisionService/taskAnswer#out": ['1.0.0'],
        "ori.api/DecisionService/taskDecisions#err": ['1.0.0'],
        "ori.api/DecisionService/taskDecisions#in": ['1.0.0'],
        "ori.api/DecisionService/taskDecisions#out": ['1.0.0'],
        "ori.api/FlowService/flowAwait#err": ['1.0.0'],
        "ori.api/FlowService/flowAwait#in": ['1.0.0'],
        "ori.api/FlowService/flowAwait#out": ['1.0.0'],
        "ori.api/FlowService/flowBudgetAdopt#err": ['1.0.0'],
        "ori.api/FlowService/flowBudgetAdopt#in": ['1.0.0'],
        "ori.api/FlowService/flowBudgetAdopt#out": ['1.0.0'],
        "ori.api/FlowService/flowClose#err": ['1.0.0'],
        "ori.api/FlowService/flowClose#in": ['1.0.0'],
        "ori.api/FlowService/flowClose#out": ['1.0.0'],
        "ori.api/FlowService/flowList#err": ['1.0.0'],
        "ori.api/FlowService/flowList#in": ['1.0.0'],
        "ori.api/FlowService/flowList#out": ['1.0.0'],
        "ori.api/FlowService/flowPassAdvance#err": ['1.0.0'],
        "ori.api/FlowService/flowPassAdvance#in": ['1.0.0'],
        "ori.api/FlowService/flowPassAdvance#out": ['1.0.0'],
        "ori.api/FlowService/flowPassAssertIdle#err": ['1.0.0'],
        "ori.api/FlowService/flowPassAssertIdle#in": ['1.0.0'],
        "ori.api/FlowService/flowPassAssertIdle#out": ['1.0.0'],
        "ori.api/FlowService/flowPassFinish#err": ['1.0.0'],
        "ori.api/FlowService/flowPassFinish#in": ['1.0.0'],
        "ori.api/FlowService/flowPassFinish#out": ['1.0.0'],
        "ori.api/FlowService/flowPassReserve#err": ['1.0.0'],
        "ori.api/FlowService/flowPassReserve#in": ['1.0.0'],
        "ori.api/FlowService/flowPassReserve#out": ['1.0.0'],
        "ori.api/FlowService/flowPause#err": ['1.0.0'],
        "ori.api/FlowService/flowPause#in": ['1.0.0'],
        "ori.api/FlowService/flowPause#out": ['1.0.0'],
        "ori.api/FlowService/flowResume#err": ['1.0.0'],
        "ori.api/FlowService/flowResume#in": ['1.0.0'],
        "ori.api/FlowService/flowResume#out": ['1.0.0'],
        "ori.api/FlowService/flowStart#err": ['1.0.0'],
        "ori.api/FlowService/flowStart#in": ['1.0.0'],
        "ori.api/FlowService/flowStart#out": ['1.0.0'],
        "ori.api/FlowService/flowStartPass#err": ['1.0.0'],
        "ori.api/FlowService/flowStartPass#in": ['1.0.0'],
        "ori.api/FlowService/flowStartPass#out": ['1.0.0'],
        "ori.api/FlowService/flowStatus#err": ['1.0.0'],
        "ori.api/FlowService/flowStatus#in": ['1.0.0'],
        "ori.api/FlowService/flowStatus#out": ['1.0.0'],
        "ori.api/ProjectService/projectAdd#err": ['1.0.0'],
        "ori.api/ProjectService/projectAdd#in": ['1.0.0'],
        "ori.api/ProjectService/projectAdd#out": ['1.0.0'],
        "ori.api/ProjectService/projectList#err": ['1.0.0'],
        "ori.api/ProjectService/projectList#in": ['1.0.0'],
        "ori.api/ProjectService/projectList#out": ['1.0.0'],
        "ori.api/ProjectService/projectRemove#err": ['1.0.0'],
        "ori.api/ProjectService/projectRemove#in": ['1.0.0'],
        "ori.api/ProjectService/projectRemove#out": ['1.0.0'],
        "ori.api/ProjectService/projectResolve#err": ['1.0.0'],
        "ori.api/ProjectService/projectResolve#in": ['1.0.0'],
        "ori.api/ProjectService/projectResolve#out": ['1.0.0'],
        "ori.api/ProjectService/projectStatus#err": ['1.0.0'],
        "ori.api/ProjectService/projectStatus#in": ['1.0.0'],
        "ori.api/ProjectService/projectStatus#out": ['1.0.0'],
        "ori.api/SearchService/searchQuery#err": ['1.0.0'],
        "ori.api/SearchService/searchQuery#in": ['1.0.0'],
        "ori.api/SearchService/searchQuery#out": ['1.0.0'],
        "ori.api/SearchService/searchRead#err": ['1.0.0'],
        "ori.api/SearchService/searchRead#in": ['1.0.0'],
        "ori.api/SearchService/searchRead#out": ['1.0.0'],
        "ori.api/StatusService/getVersionInfo#err": ['1.0.0'],
        "ori.api/StatusService/getVersionInfo#in": ['1.0.0'],
        "ori.api/StatusService/getVersionInfo#out": ['1.0.0'],
        "ori.api/StatusService/settings#err": ['1.0.0'],
        "ori.api/StatusService/settings#in": ['1.0.0'],
        "ori.api/StatusService/settings#out": ['1.0.0'],
        "ori.api/StatusService/streams#err": ['1.0.0'],
        "ori.api/StatusService/streams#in": ['1.0.0'],
        "ori.api/StatusService/streams#out": ['1.0.0'],
        "ori.api/TaskService/taskAdd#err": ['1.0.0'],
        "ori.api/TaskService/taskAdd#in": ['1.0.0'],
        "ori.api/TaskService/taskAdd#out": ['1.0.0'],
        "ori.api/TaskService/taskArchive#err": ['1.0.0'],
        "ori.api/TaskService/taskArchive#in": ['1.0.0'],
        "ori.api/TaskService/taskArchive#out": ['1.0.0'],
        "ori.api/TaskService/taskContext#err": ['1.0.0'],
        "ori.api/TaskService/taskContext#in": ['1.0.0'],
        "ori.api/TaskService/taskContext#out": ['1.0.0'],
        "ori.api/TaskService/taskDelete#err": ['1.0.0'],
        "ori.api/TaskService/taskDelete#in": ['1.0.0'],
        "ori.api/TaskService/taskDelete#out": ['1.0.0'],
        "ori.api/TaskService/taskHistory#err": ['1.0.0'],
        "ori.api/TaskService/taskHistory#in": ['1.0.0'],
        "ori.api/TaskService/taskHistory#out": ['1.0.0'],
        "ori.api/TaskService/taskLink#err": ['1.0.0'],
        "ori.api/TaskService/taskLink#in": ['1.0.0'],
        "ori.api/TaskService/taskLink#out": ['1.0.0'],
        "ori.api/TaskService/taskLinks#err": ['1.0.0'],
        "ori.api/TaskService/taskLinks#in": ['1.0.0'],
        "ori.api/TaskService/taskLinks#out": ['1.0.0'],
        "ori.api/TaskService/taskList#err": ['1.0.0'],
        "ori.api/TaskService/taskList#in": ['1.0.0'],
        "ori.api/TaskService/taskList#out": ['1.0.0'],
        "ori.api/TaskService/taskLog#err": ['1.0.0'],
        "ori.api/TaskService/taskLog#in": ['1.0.0'],
        "ori.api/TaskService/taskLog#out": ['1.0.0'],
        "ori.api/TaskService/taskMove#err": ['1.0.0'],
        "ori.api/TaskService/taskMove#in": ['1.0.0'],
        "ori.api/TaskService/taskMove#out": ['1.0.0'],
        "ori.api/TaskService/taskNote#err": ['1.0.0'],
        "ori.api/TaskService/taskNote#in": ['1.0.0'],
        "ori.api/TaskService/taskNote#out": ['1.0.0'],
        "ori.api/TaskService/taskProjects#err": ['1.0.0'],
        "ori.api/TaskService/taskProjects#in": ['1.0.0'],
        "ori.api/TaskService/taskProjects#out": ['1.0.0'],
        "ori.api/TaskService/taskRead#err": ['1.0.0'],
        "ori.api/TaskService/taskRead#in": ['1.0.0'],
        "ori.api/TaskService/taskRead#out": ['1.0.0'],
        "ori.api/TaskService/taskReopen#err": ['1.0.0'],
        "ori.api/TaskService/taskReopen#in": ['1.0.0'],
        "ori.api/TaskService/taskReopen#out": ['1.0.0'],
        "ori.api/TaskService/taskShow#err": ['1.0.0'],
        "ori.api/TaskService/taskShow#in": ['1.0.0'],
        "ori.api/TaskService/taskShow#out": ['1.0.0'],
        "ori.api/TaskService/taskTags#err": ['1.0.0'],
        "ori.api/TaskService/taskTags#in": ['1.0.0'],
        "ori.api/TaskService/taskTags#out": ['1.0.0'],
        "ori.api/TaskService/taskUnlink#err": ['1.0.0'],
        "ori.api/TaskService/taskUnlink#in": ['1.0.0'],
        "ori.api/TaskService/taskUnlink#out": ['1.0.0'],
        "ori.api/TaskService/taskUpdate#err": ['1.0.0'],
        "ori.api/TaskService/taskUpdate#in": ['1.0.0'],
        "ori.api/TaskService/taskUpdate#out": ['1.0.0'],
        "ori.api/TaskService/taskUpdateBulk#err": ['1.0.0'],
        "ori.api/TaskService/taskUpdateBulk#in": ['1.0.0'],
        "ori.api/TaskService/taskUpdateBulk#out": ['1.0.0'],
        "ori.api/[ori.api/:#Answer]#Choice": ['1.0.0'],
        "ori.api/[ori.api/:#Answer]#Literal": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Adoption": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Archive": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Creation": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Decision": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#File": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#FlowChange": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Log": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Movement": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Note": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Pass": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Relation": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Retirement": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Transition": ['1.0.0'],
        "ori.api/[ori.api/:#EventData]#Update": ['1.0.0'],
    };
    private static readonly FORWARD: { readonly [typeId: string]: { readonly [version: string]: string } } = {
        "ori.api/:#ActivityService": { '1.0.0': 'identical' },
        "ori.api/:#Answer": { '1.0.0': 'identical' },
        "ori.api/:#ArchiveInfo": { '1.0.0': 'identical' },
        "ori.api/:#Artifact": { '1.0.0': 'identical' },
        "ori.api/:#ArtifactChange": { '1.0.0': 'identical' },
        "ori.api/:#ArtifactService": { '1.0.0': 'identical' },
        "ori.api/:#ArtifactTarget": { '1.0.0': 'identical' },
        "ori.api/:#ArtifactUpdate": { '1.0.0': 'identical' },
        "ori.api/:#ArtifactVersion": { '1.0.0': 'identical' },
        "ori.api/:#AttentionItem": { '1.0.0': 'identical' },
        "ori.api/:#Author": { '1.0.0': 'identical' },
        "ori.api/:#BranchCounts": { '1.0.0': 'identical' },
        "ori.api/:#Budget": { '1.0.0': 'identical' },
        "ori.api/:#BudgetReceipt": { '1.0.0': 'identical' },
        "ori.api/:#ContextBlocker": { '1.0.0': 'identical' },
        "ori.api/:#ContextDecision": { '1.0.0': 'identical' },
        "ori.api/:#ContextEvidence": { '1.0.0': 'identical' },
        "ori.api/:#ContextFinding": { '1.0.0': 'identical' },
        "ori.api/:#ContextFlow": { '1.0.0': 'identical' },
        "ori.api/:#ContextPass": { '1.0.0': 'identical' },
        "ori.api/:#ContextTask": { '1.0.0': 'identical' },
        "ori.api/:#Continuation": { '1.0.0': 'identical' },
        "ori.api/:#Coverage": { '1.0.0': 'identical' },
        "ori.api/:#DashboardCounts": { '1.0.0': 'identical' },
        "ori.api/:#DatabaseHeader": { '1.0.0': 'identical' },
        "ori.api/:#DecisionService": { '1.0.0': 'identical' },
        "ori.api/:#DecisionSummary": { '1.0.0': 'identical' },
        "ori.api/:#Event": { '1.0.0': 'identical' },
        "ori.api/:#EventData": { '1.0.0': 'identical' },
        "ori.api/:#Failure": { '1.0.0': 'identical' },
        "ori.api/:#FailureDetail": { '1.0.0': 'identical' },
        "ori.api/:#Flow": { '1.0.0': 'identical' },
        "ori.api/:#FlowService": { '1.0.0': 'identical' },
        "ori.api/:#FlowSummary": { '1.0.0': 'identical' },
        "ori.api/:#Highlight": { '1.0.0': 'identical' },
        "ori.api/:#LinkPeer": { '1.0.0': 'identical' },
        "ori.api/:#ListedLink": { '1.0.0': 'identical' },
        "ori.api/:#MoreAttention": { '1.0.0': 'identical' },
        "ori.api/:#Move": { '1.0.0': 'identical' },
        "ori.api/:#NotePreview": { '1.0.0': 'identical' },
        "ori.api/:#OpenPass": { '1.0.0': 'identical' },
        "ori.api/:#OptionPreview": { '1.0.0': 'identical' },
        "ori.api/:#PassReference": { '1.0.0': 'identical' },
        "ori.api/:#PendingDecision": { '1.0.0': 'identical' },
        "ori.api/:#PreviousFlow": { '1.0.0': 'identical' },
        "ori.api/:#ProjectService": { '1.0.0': 'identical' },
        "ori.api/:#ProjectSummary": { '1.0.0': 'identical' },
        "ori.api/:#ReviewGate": { '1.0.0': 'identical' },
        "ori.api/:#SearchHit": { '1.0.0': 'identical' },
        "ori.api/:#SearchService": { '1.0.0': 'identical' },
        "ori.api/:#StatusService": { '1.0.0': 'identical' },
        "ori.api/:#TagCount": { '1.0.0': 'identical' },
        "ori.api/:#TaskCounts": { '1.0.0': 'identical' },
        "ori.api/:#TaskDetail": { '1.0.0': 'identical' },
        "ori.api/:#TaskLink": { '1.0.0': 'identical' },
        "ori.api/:#TaskNote": { '1.0.0': 'identical' },
        "ori.api/:#TaskPatch": { '1.0.0': 'identical' },
        "ori.api/:#TaskReceipt": { '1.0.0': 'identical' },
        "ori.api/:#TaskRef": { '1.0.0': 'identical' },
        "ori.api/:#TaskService": { '1.0.0': 'identical' },
        "ori.api/:#TaskStatusChange": { '1.0.0': 'identical' },
        "ori.api/:#TaskStatusHistory": { '1.0.0': 'identical' },
        "ori.api/:#TaskSummary": { '1.0.0': 'identical' },
        "ori.api/:#TaskTarget": { '1.0.0': 'identical' },
        "ori.api/:#TextChange": { '1.0.0': 'identical' },
        "ori.api/:#UnavailableProject": { '1.0.0': 'identical' },
        "ori.api/:#UnavailableSource": { '1.0.0': 'identical' },
        "ori.api/:#UploadStatusInfo": { '1.0.0': 'identical' },
        "ori.api/:#Wait": { '1.0.0': 'identical' },
        "ori.api/ActivityService/recap#err": { '1.0.0': 'identical' },
        "ori.api/ActivityService/recap#in": { '1.0.0': 'identical' },
        "ori.api/ActivityService/recap#out": { '1.0.0': 'identical' },
        "ori.api/ActivityService/timeline#err": { '1.0.0': 'identical' },
        "ori.api/ActivityService/timeline#in": { '1.0.0': 'identical' },
        "ori.api/ActivityService/timeline#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactAdd#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactAdd#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactAdd#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactDelete#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactDelete#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactDelete#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactLink#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactLink#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactLink#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactList#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactList#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactList#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRead#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRead#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRead#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRemove#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRemove#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactRemove#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactShow#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactShow#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactShow#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUpdate#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUpdate#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUpdate#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadBegin#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadBegin#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadBegin#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadChunk#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadChunk#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadChunk#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadFinish#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadFinish#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadFinish#out": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadStatus#err": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadStatus#in": { '1.0.0': 'identical' },
        "ori.api/ArtifactService/artifactUploadStatus#out": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskAnswer#err": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskAnswer#in": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskAnswer#out": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskDecisions#err": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskDecisions#in": { '1.0.0': 'identical' },
        "ori.api/DecisionService/taskDecisions#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowAwait#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowAwait#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowAwait#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowBudgetAdopt#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowBudgetAdopt#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowBudgetAdopt#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowClose#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowClose#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowClose#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowList#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowList#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowList#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAdvance#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAdvance#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAdvance#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAssertIdle#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAssertIdle#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassAssertIdle#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassFinish#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassFinish#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassFinish#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassReserve#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassReserve#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPassReserve#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPause#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPause#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowPause#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowResume#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowResume#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowResume#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStart#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStart#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStart#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStartPass#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStartPass#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStartPass#out": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStatus#err": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStatus#in": { '1.0.0': 'identical' },
        "ori.api/FlowService/flowStatus#out": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectAdd#err": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectAdd#in": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectAdd#out": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectList#err": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectList#in": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectList#out": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectRemove#err": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectRemove#in": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectRemove#out": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectResolve#err": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectResolve#in": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectResolve#out": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectStatus#err": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectStatus#in": { '1.0.0': 'identical' },
        "ori.api/ProjectService/projectStatus#out": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchQuery#err": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchQuery#in": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchQuery#out": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchRead#err": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchRead#in": { '1.0.0': 'identical' },
        "ori.api/SearchService/searchRead#out": { '1.0.0': 'identical' },
        "ori.api/StatusService/getVersionInfo#err": { '1.0.0': 'identical' },
        "ori.api/StatusService/getVersionInfo#in": { '1.0.0': 'identical' },
        "ori.api/StatusService/getVersionInfo#out": { '1.0.0': 'identical' },
        "ori.api/StatusService/settings#err": { '1.0.0': 'identical' },
        "ori.api/StatusService/settings#in": { '1.0.0': 'identical' },
        "ori.api/StatusService/settings#out": { '1.0.0': 'identical' },
        "ori.api/StatusService/streams#err": { '1.0.0': 'identical' },
        "ori.api/StatusService/streams#in": { '1.0.0': 'identical' },
        "ori.api/StatusService/streams#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskAdd#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskAdd#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskAdd#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskArchive#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskArchive#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskArchive#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskContext#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskContext#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskContext#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskDelete#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskDelete#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskDelete#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskHistory#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskHistory#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskHistory#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLink#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLink#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLink#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLinks#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLinks#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLinks#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskList#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskList#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskList#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLog#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLog#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskLog#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskMove#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskMove#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskMove#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskNote#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskNote#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskNote#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskProjects#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskProjects#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskProjects#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskRead#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskRead#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskRead#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskReopen#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskReopen#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskReopen#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskShow#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskShow#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskShow#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskTags#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskTags#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskTags#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUnlink#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUnlink#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUnlink#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdate#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdate#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdate#out": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdateBulk#err": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdateBulk#in": { '1.0.0': 'identical' },
        "ori.api/TaskService/taskUpdateBulk#out": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#Answer]#Choice": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#Answer]#Literal": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Adoption": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Archive": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Creation": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Decision": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#File": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#FlowChange": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Log": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Movement": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Note": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Pass": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Relation": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Retirement": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Transition": { '1.0.0': 'identical' },
        "ori.api/[ori.api/:#EventData]#Update": { '1.0.0': 'identical' },
    };
    public sameInVersions(typeId: string): string[] { return [...(DomainOriApiV1_0_0Meta.SAME_IN[typeId] ?? [])]; }
    public forwardReadableVersions(typeId: string): { readonly [version: string]: string } { return DomainOriApiV1_0_0Meta.FORWARD[typeId] ?? {}; }
}

export class DomainOriApiFacade extends BaboonCodecsFacade {
    constructor() {
        super();
        this.register(
            new BaboonDomainVersion('ori.api', '1.0.0'),
            () => new DomainOriApiV1_0_0JsonCodecs(),
            () => new DomainOriApiV1_0_0UebaCodecs(),
            () => new DomainOriApiV1_0_0Conversions(),
            () => new DomainOriApiV1_0_0Meta(),
        );
    }
}