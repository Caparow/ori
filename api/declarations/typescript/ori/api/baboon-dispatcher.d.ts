import { BaboonCodecContext } from '../../BaboonSharedRuntime';
import { type ActivityService } from './activity-service/service';
import { type ArtifactService } from './artifact-service/service';
import { type DecisionService } from './decision-service/service';
import { type FlowService } from './flow-service/service';
import { type ProjectService } from './project-service/service';
import { type SearchService } from './search-service/service';
import { type StatusService } from './status-service/service';
import { type TaskService } from './task-service/service';
export declare function dispatchUeba(serviceName: string, methodName: string, data: Uint8Array, impls: {
    ActivityService: ActivityService;
    ArtifactService: ArtifactService;
    DecisionService: DecisionService;
    FlowService: FlowService;
    ProjectService: ProjectService;
    SearchService: SearchService;
    StatusService: StatusService;
    TaskService: TaskService;
}, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare function dispatchJson(serviceName: string, methodName: string, data: string, impls: {
    ActivityService: ActivityService;
    ArtifactService: ArtifactService;
    DecisionService: DecisionService;
    FlowService: FlowService;
    ProjectService: ProjectService;
    SearchService: SearchService;
    StatusService: StatusService;
    TaskService: TaskService;
}, ctx: BaboonCodecContext): Promise<string>;
