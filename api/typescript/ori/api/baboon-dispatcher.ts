import {BaboonCodecContext, BaboonWiringException} from '../../BaboonSharedRuntime'
import {type ActivityService} from './activity-service/service'
import {invokeJson_ActivityService, invokeUeba_ActivityService} from './activity-service/wiring'
import {type ArtifactService} from './artifact-service/service'
import {invokeJson_ArtifactService, invokeUeba_ArtifactService} from './artifact-service/wiring'
import {type DecisionService} from './decision-service/service'
import {invokeJson_DecisionService, invokeUeba_DecisionService} from './decision-service/wiring'
import {type FlowService} from './flow-service/service'
import {invokeJson_FlowService, invokeUeba_FlowService} from './flow-service/wiring'
import {type ProjectService} from './project-service/service'
import {invokeJson_ProjectService, invokeUeba_ProjectService} from './project-service/wiring'
import {type SearchService} from './search-service/service'
import {invokeJson_SearchService, invokeUeba_SearchService} from './search-service/wiring'
import {type StatusService} from './status-service/service'
import {invokeJson_StatusService, invokeUeba_StatusService} from './status-service/wiring'
import {type TaskService} from './task-service/service'
import {invokeJson_TaskService, invokeUeba_TaskService} from './task-service/wiring'

export async function dispatchUeba(
    serviceName: string,
    methodName: string,
    data: Uint8Array,
    impls: {ActivityService: ActivityService; ArtifactService: ArtifactService; DecisionService: DecisionService; FlowService: FlowService; ProjectService: ProjectService; SearchService: SearchService; StatusService: StatusService; TaskService: TaskService},
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (serviceName) {
        case "ActivityService":
            return await invokeUeba_ActivityService({ serviceName, methodName }, data, impls.ActivityService, ctx);
        case "ArtifactService":
            return await invokeUeba_ArtifactService({ serviceName, methodName }, data, impls.ArtifactService, ctx);
        case "DecisionService":
            return await invokeUeba_DecisionService({ serviceName, methodName }, data, impls.DecisionService, ctx);
        case "FlowService":
            return await invokeUeba_FlowService({ serviceName, methodName }, data, impls.FlowService, ctx);
        case "ProjectService":
            return await invokeUeba_ProjectService({ serviceName, methodName }, data, impls.ProjectService, ctx);
        case "SearchService":
            return await invokeUeba_SearchService({ serviceName, methodName }, data, impls.SearchService, ctx);
        case "StatusService":
            return await invokeUeba_StatusService({ serviceName, methodName }, data, impls.StatusService, ctx);
        case "TaskService":
            return await invokeUeba_TaskService({ serviceName, methodName }, data, impls.TaskService, ctx);
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method: { serviceName, methodName } });
    }
}

export async function dispatchJson(
    serviceName: string,
    methodName: string,
    data: string,
    impls: {ActivityService: ActivityService; ArtifactService: ArtifactService; DecisionService: DecisionService; FlowService: FlowService; ProjectService: ProjectService; SearchService: SearchService; StatusService: StatusService; TaskService: TaskService},
    ctx: BaboonCodecContext
): Promise<string> {
    switch (serviceName) {
        case "ActivityService":
            return await invokeJson_ActivityService({ serviceName, methodName }, data, impls.ActivityService, ctx);
        case "ArtifactService":
            return await invokeJson_ArtifactService({ serviceName, methodName }, data, impls.ArtifactService, ctx);
        case "DecisionService":
            return await invokeJson_DecisionService({ serviceName, methodName }, data, impls.DecisionService, ctx);
        case "FlowService":
            return await invokeJson_FlowService({ serviceName, methodName }, data, impls.FlowService, ctx);
        case "ProjectService":
            return await invokeJson_ProjectService({ serviceName, methodName }, data, impls.ProjectService, ctx);
        case "SearchService":
            return await invokeJson_SearchService({ serviceName, methodName }, data, impls.SearchService, ctx);
        case "StatusService":
            return await invokeJson_StatusService({ serviceName, methodName }, data, impls.StatusService, ctx);
        case "TaskService":
            return await invokeJson_TaskService({ serviceName, methodName }, data, impls.TaskService, ctx);
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method: { serviceName, methodName } });
    }
}