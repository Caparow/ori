import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {ArchiveInfo, ArchiveInfo_JsonCodec, ArchiveInfo_UEBACodec} from './ArchiveInfo'
import {Artifact, Artifact_JsonCodec, Artifact_UEBACodec} from './Artifact'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'
import {BranchCounts, BranchCounts_JsonCodec, BranchCounts_UEBACodec} from './BranchCounts'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'
import {NotePreview, NotePreview_JsonCodec, NotePreview_UEBACodec} from './NotePreview'
import {PendingDecision, PendingDecision_JsonCodec, PendingDecision_UEBACodec} from './PendingDecision'
import {TaskCounts, TaskCounts_JsonCodec, TaskCounts_UEBACodec} from './TaskCounts'
import {TaskNote, TaskNote_JsonCodec, TaskNote_UEBACodec} from './TaskNote'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'

export class TaskDetail implements BaboonGeneratedLatest {
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _project: string;
    private readonly _id: string;
    private readonly _parent: string | undefined;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _tags: Array<string>;
    private readonly _status: string;
    private readonly _revision: bigint;
    private readonly _archived: boolean;
    private readonly _parentTitle: string | undefined;
    private readonly _root: TaskRef;
    private readonly _createdAt: string | undefined;
    private readonly _updatedAt: string | undefined;
    private readonly _author: Author | undefined;
    private readonly _origin: string | undefined;
    private readonly _desc: string | undefined;
    private readonly _requirements: Array<string> | undefined;
    private readonly _acceptance: string | undefined;
    private readonly _next: string | undefined;
    private readonly _position: string | undefined;
    private readonly _assignee: string | undefined;
    private readonly _disposition: string | undefined;
    private readonly _workingRevision: string | undefined;
    private readonly _prUrl: string | undefined;
    private readonly _findingKind: string | undefined;
    private readonly _findingStatus: string | undefined;
    private readonly _affected: string | undefined;
    private readonly _blocking: boolean | undefined;
    private readonly _severity: string | undefined;
    private readonly _evidence: string | undefined;
    private readonly _artifact: Artifact | undefined;
    private readonly _notes: Array<TaskNote> | undefined;
    private readonly _notesPreview: NotePreview | undefined;
    private readonly _references: Array<string> | undefined;
    private readonly _options: Array<string> | undefined;
    private readonly _freeResponse: boolean | undefined;
    private readonly _reason: string | undefined;
    private readonly _answeredAt: string | undefined;
    private readonly _optionsTotal: bigint | undefined;
    private readonly _archive: ArchiveInfo | undefined;
    private readonly _resolution: string | undefined;
    private readonly _answer: string | undefined;
    private readonly _chosenOption: bigint | undefined;
    private readonly _answerer: Author | undefined;
    private readonly _ancestorHistorical: boolean | undefined;
    private readonly _historical: boolean;
    private readonly _needsInput: boolean;
    private readonly _pendingDecision: PendingDecision | undefined;
    private readonly _counts: TaskCounts;
    private readonly _branchCounts: BranchCounts;
    private readonly _ancestors: Array<TaskRef>;
    private readonly _ancestorsOmitted: bigint;
    private readonly _continuations: Array<Continuation> | undefined;
    private readonly _flowStartEvent: string | undefined;

    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, project: string, id: string, parent: string | undefined, type_: string, title: string, tags: Array<string>, status: string, revision: bigint, archived: boolean, parentTitle: string | undefined, root: TaskRef, createdAt: string | undefined, updatedAt: string | undefined, author: Author | undefined, origin: string | undefined, desc: string | undefined, requirements: Array<string> | undefined, acceptance: string | undefined, next: string | undefined, position: string | undefined, assignee: string | undefined, disposition: string | undefined, workingRevision: string | undefined, prUrl: string | undefined, findingKind: string | undefined, findingStatus: string | undefined, affected: string | undefined, blocking: boolean | undefined, severity: string | undefined, evidence: string | undefined, artifact: Artifact | undefined, notes: Array<TaskNote> | undefined, notesPreview: NotePreview | undefined, references: Array<string> | undefined, options: Array<string> | undefined, freeResponse: boolean | undefined, reason: string | undefined, answeredAt: string | undefined, optionsTotal: bigint | undefined, archive: ArchiveInfo | undefined, resolution: string | undefined, answer: string | undefined, chosenOption: bigint | undefined, answerer: Author | undefined, ancestorHistorical: boolean | undefined, historical: boolean, needsInput: boolean, pendingDecision: PendingDecision | undefined, counts: TaskCounts, branchCounts: BranchCounts, ancestors: Array<TaskRef>, ancestorsOmitted: bigint, continuations: Array<Continuation> | undefined, flowStartEvent: string | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._project = project
        this._id = id
        this._parent = parent
        this._type = type_
        this._title = title
        this._tags = tags
        this._status = status
        this._revision = revision
        this._archived = archived
        this._parentTitle = parentTitle
        this._root = root
        this._createdAt = createdAt
        this._updatedAt = updatedAt
        this._author = author
        this._origin = origin
        this._desc = desc
        this._requirements = requirements
        this._acceptance = acceptance
        this._next = next
        this._position = position
        this._assignee = assignee
        this._disposition = disposition
        this._workingRevision = workingRevision
        this._prUrl = prUrl
        this._findingKind = findingKind
        this._findingStatus = findingStatus
        this._affected = affected
        this._blocking = blocking
        this._severity = severity
        this._evidence = evidence
        this._artifact = artifact
        this._notes = notes
        this._notesPreview = notesPreview
        this._references = references
        this._options = options
        this._freeResponse = freeResponse
        this._reason = reason
        this._answeredAt = answeredAt
        this._optionsTotal = optionsTotal
        this._archive = archive
        this._resolution = resolution
        this._answer = answer
        this._chosenOption = chosenOption
        this._answerer = answerer
        this._ancestorHistorical = ancestorHistorical
        this._historical = historical
        this._needsInput = needsInput
        this._pendingDecision = pendingDecision
        this._counts = counts
        this._branchCounts = branchCounts
        this._ancestors = ancestors
        this._ancestorsOmitted = ancestorsOmitted
        this._continuations = continuations
        this._flowStartEvent = flowStartEvent
    }

    public get lens(): string | undefined {
        return this._lens;
    }
    public get verdict(): string | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): string | undefined {
        return this._revisionReviewed;
    }
    public get project(): string {
        return this._project;
    }
    public get id(): string {
        return this._id;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get type_(): string {
        return this._type;
    }
    public get title(): string {
        return this._title;
    }
    public get tags(): Array<string> {
        return this._tags;
    }
    public get status(): string {
        return this._status;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get parentTitle(): string | undefined {
        return this._parentTitle;
    }
    public get root(): TaskRef {
        return this._root;
    }
    public get createdAt(): string | undefined {
        return this._createdAt;
    }
    public get updatedAt(): string | undefined {
        return this._updatedAt;
    }
    public get author(): Author | undefined {
        return this._author;
    }
    public get origin(): string | undefined {
        return this._origin;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get requirements(): Array<string> | undefined {
        return this._requirements;
    }
    public get acceptance(): string | undefined {
        return this._acceptance;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get position(): string | undefined {
        return this._position;
    }
    public get assignee(): string | undefined {
        return this._assignee;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }
    public get prUrl(): string | undefined {
        return this._prUrl;
    }
    public get findingKind(): string | undefined {
        return this._findingKind;
    }
    public get findingStatus(): string | undefined {
        return this._findingStatus;
    }
    public get affected(): string | undefined {
        return this._affected;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get artifact(): Artifact | undefined {
        return this._artifact;
    }
    public get notes(): Array<TaskNote> | undefined {
        return this._notes;
    }
    public get notesPreview(): NotePreview | undefined {
        return this._notesPreview;
    }
    public get references(): Array<string> | undefined {
        return this._references;
    }
    public get options(): Array<string> | undefined {
        return this._options;
    }
    public get freeResponse(): boolean | undefined {
        return this._freeResponse;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get answeredAt(): string | undefined {
        return this._answeredAt;
    }
    public get optionsTotal(): bigint | undefined {
        return this._optionsTotal;
    }
    public get archive(): ArchiveInfo | undefined {
        return this._archive;
    }
    public get resolution(): string | undefined {
        return this._resolution;
    }
    public get answer(): string | undefined {
        return this._answer;
    }
    public get chosenOption(): bigint | undefined {
        return this._chosenOption;
    }
    public get answerer(): Author | undefined {
        return this._answerer;
    }
    public get ancestorHistorical(): boolean | undefined {
        return this._ancestorHistorical;
    }
    public get historical(): boolean {
        return this._historical;
    }
    public get needsInput(): boolean {
        return this._needsInput;
    }
    public get pendingDecision(): PendingDecision | undefined {
        return this._pendingDecision;
    }
    public get counts(): TaskCounts {
        return this._counts;
    }
    public get branchCounts(): BranchCounts {
        return this._branchCounts;
    }
    public get ancestors(): Array<TaskRef> {
        return this._ancestors;
    }
    public get ancestorsOmitted(): bigint {
        return this._ancestorsOmitted;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }
    public get flowStartEvent(): string | undefined {
        return this._flowStartEvent;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            project: this._project,
            id: this._id,
            parent: this._parent !== undefined ? this._parent : undefined,
            type: this._type,
            title: this._title,
            tags: this._tags,
            status: this._status,
            revision: this._revision,
            archived: this._archived,
            parentTitle: this._parentTitle !== undefined ? this._parentTitle : undefined,
            root: this._root,
            createdAt: this._createdAt !== undefined ? this._createdAt : undefined,
            updatedAt: this._updatedAt !== undefined ? this._updatedAt : undefined,
            author: this._author !== undefined ? this._author : undefined,
            origin: this._origin !== undefined ? this._origin : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            requirements: this._requirements !== undefined ? this._requirements : undefined,
            acceptance: this._acceptance !== undefined ? this._acceptance : undefined,
            next: this._next !== undefined ? this._next : undefined,
            position: this._position !== undefined ? this._position : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined,
            prUrl: this._prUrl !== undefined ? this._prUrl : undefined,
            findingKind: this._findingKind !== undefined ? this._findingKind : undefined,
            findingStatus: this._findingStatus !== undefined ? this._findingStatus : undefined,
            affected: this._affected !== undefined ? this._affected : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            notes: this._notes !== undefined ? this._notes : undefined,
            notesPreview: this._notesPreview !== undefined ? this._notesPreview : undefined,
            references: this._references !== undefined ? this._references : undefined,
            options: this._options !== undefined ? this._options : undefined,
            freeResponse: this._freeResponse !== undefined ? this._freeResponse : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            answeredAt: this._answeredAt !== undefined ? this._answeredAt : undefined,
            optionsTotal: this._optionsTotal !== undefined ? this._optionsTotal : undefined,
            archive: this._archive !== undefined ? this._archive : undefined,
            resolution: this._resolution !== undefined ? this._resolution : undefined,
            answer: this._answer !== undefined ? this._answer : undefined,
            chosenOption: this._chosenOption !== undefined ? this._chosenOption : undefined,
            answerer: this._answerer !== undefined ? this._answerer : undefined,
            ancestorHistorical: this._ancestorHistorical !== undefined ? this._ancestorHistorical : undefined,
            historical: this._historical,
            needsInput: this._needsInput,
            pendingDecision: this._pendingDecision !== undefined ? this._pendingDecision : undefined,
            counts: this._counts,
            branchCounts: this._branchCounts,
            ancestors: this._ancestors,
            ancestorsOmitted: this._ancestorsOmitted,
            continuations: this._continuations !== undefined ? this._continuations : undefined,
            flowStartEvent: this._flowStartEvent !== undefined ? this._flowStartEvent : undefined
        };
    }

    public with(overrides: {lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; project?: string; id?: string; parent?: string | undefined; type?: string; title?: string; tags?: Array<string>; status?: string; revision?: bigint; archived?: boolean; parentTitle?: string | undefined; root?: TaskRef; createdAt?: string | undefined; updatedAt?: string | undefined; author?: Author | undefined; origin?: string | undefined; desc?: string | undefined; requirements?: Array<string> | undefined; acceptance?: string | undefined; next?: string | undefined; position?: string | undefined; assignee?: string | undefined; disposition?: string | undefined; workingRevision?: string | undefined; prUrl?: string | undefined; findingKind?: string | undefined; findingStatus?: string | undefined; affected?: string | undefined; blocking?: boolean | undefined; severity?: string | undefined; evidence?: string | undefined; artifact?: Artifact | undefined; notes?: Array<TaskNote> | undefined; notesPreview?: NotePreview | undefined; references?: Array<string> | undefined; options?: Array<string> | undefined; freeResponse?: boolean | undefined; reason?: string | undefined; answeredAt?: string | undefined; optionsTotal?: bigint | undefined; archive?: ArchiveInfo | undefined; resolution?: string | undefined; answer?: string | undefined; chosenOption?: bigint | undefined; answerer?: Author | undefined; ancestorHistorical?: boolean | undefined; historical?: boolean; needsInput?: boolean; pendingDecision?: PendingDecision | undefined; counts?: TaskCounts; branchCounts?: BranchCounts; ancestors?: Array<TaskRef>; ancestorsOmitted?: bigint; continuations?: Array<Continuation> | undefined; flowStartEvent?: string | undefined}): TaskDetail {
        return new TaskDetail(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'project' in overrides ? overrides.project! : this._project,
            'id' in overrides ? overrides.id! : this._id,
            'parent' in overrides ? overrides.parent! : this._parent,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'tags' in overrides ? overrides.tags! : this._tags,
            'status' in overrides ? overrides.status! : this._status,
            'revision' in overrides ? overrides.revision! : this._revision,
            'archived' in overrides ? overrides.archived! : this._archived,
            'parentTitle' in overrides ? overrides.parentTitle! : this._parentTitle,
            'root' in overrides ? overrides.root! : this._root,
            'createdAt' in overrides ? overrides.createdAt! : this._createdAt,
            'updatedAt' in overrides ? overrides.updatedAt! : this._updatedAt,
            'author' in overrides ? overrides.author! : this._author,
            'origin' in overrides ? overrides.origin! : this._origin,
            'desc' in overrides ? overrides.desc! : this._desc,
            'requirements' in overrides ? overrides.requirements! : this._requirements,
            'acceptance' in overrides ? overrides.acceptance! : this._acceptance,
            'next' in overrides ? overrides.next! : this._next,
            'position' in overrides ? overrides.position! : this._position,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision,
            'prUrl' in overrides ? overrides.prUrl! : this._prUrl,
            'findingKind' in overrides ? overrides.findingKind! : this._findingKind,
            'findingStatus' in overrides ? overrides.findingStatus! : this._findingStatus,
            'affected' in overrides ? overrides.affected! : this._affected,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'severity' in overrides ? overrides.severity! : this._severity,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'notes' in overrides ? overrides.notes! : this._notes,
            'notesPreview' in overrides ? overrides.notesPreview! : this._notesPreview,
            'references' in overrides ? overrides.references! : this._references,
            'options' in overrides ? overrides.options! : this._options,
            'freeResponse' in overrides ? overrides.freeResponse! : this._freeResponse,
            'reason' in overrides ? overrides.reason! : this._reason,
            'answeredAt' in overrides ? overrides.answeredAt! : this._answeredAt,
            'optionsTotal' in overrides ? overrides.optionsTotal! : this._optionsTotal,
            'archive' in overrides ? overrides.archive! : this._archive,
            'resolution' in overrides ? overrides.resolution! : this._resolution,
            'answer' in overrides ? overrides.answer! : this._answer,
            'chosenOption' in overrides ? overrides.chosenOption! : this._chosenOption,
            'answerer' in overrides ? overrides.answerer! : this._answerer,
            'ancestorHistorical' in overrides ? overrides.ancestorHistorical! : this._ancestorHistorical,
            'historical' in overrides ? overrides.historical! : this._historical,
            'needsInput' in overrides ? overrides.needsInput! : this._needsInput,
            'pendingDecision' in overrides ? overrides.pendingDecision! : this._pendingDecision,
            'counts' in overrides ? overrides.counts! : this._counts,
            'branchCounts' in overrides ? overrides.branchCounts! : this._branchCounts,
            'ancestors' in overrides ? overrides.ancestors! : this._ancestors,
            'ancestorsOmitted' in overrides ? overrides.ancestorsOmitted! : this._ancestorsOmitted,
            'continuations' in overrides ? overrides.continuations! : this._continuations,
            'flowStartEvent' in overrides ? overrides.flowStartEvent! : this._flowStartEvent
        );
    }

    public static fromPlain(obj: {lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; project: string; id: string; parent: string | undefined; type: string; title: string; tags: Array<string>; status: string; revision: bigint; archived: boolean; parentTitle: string | undefined; root: TaskRef; createdAt: string | undefined; updatedAt: string | undefined; author: Author | undefined; origin: string | undefined; desc: string | undefined; requirements: Array<string> | undefined; acceptance: string | undefined; next: string | undefined; position: string | undefined; assignee: string | undefined; disposition: string | undefined; workingRevision: string | undefined; prUrl: string | undefined; findingKind: string | undefined; findingStatus: string | undefined; affected: string | undefined; blocking: boolean | undefined; severity: string | undefined; evidence: string | undefined; artifact: Artifact | undefined; notes: Array<TaskNote> | undefined; notesPreview: NotePreview | undefined; references: Array<string> | undefined; options: Array<string> | undefined; freeResponse: boolean | undefined; reason: string | undefined; answeredAt: string | undefined; optionsTotal: bigint | undefined; archive: ArchiveInfo | undefined; resolution: string | undefined; answer: string | undefined; chosenOption: bigint | undefined; answerer: Author | undefined; ancestorHistorical: boolean | undefined; historical: boolean; needsInput: boolean; pendingDecision: PendingDecision | undefined; counts: TaskCounts; branchCounts: BranchCounts; ancestors: Array<TaskRef>; ancestorsOmitted: bigint; continuations: Array<Continuation> | undefined; flowStartEvent: string | undefined}): TaskDetail {
        return new TaskDetail(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.project,
            obj.id,
            obj.parent,
            obj.type,
            obj.title,
            obj.tags,
            obj.status,
            obj.revision,
            obj.archived,
            obj.parentTitle,
            obj.root,
            obj.createdAt,
            obj.updatedAt,
            obj.author,
            obj.origin,
            obj.desc,
            obj.requirements,
            obj.acceptance,
            obj.next,
            obj.position,
            obj.assignee,
            obj.disposition,
            obj.workingRevision,
            obj.prUrl,
            obj.findingKind,
            obj.findingStatus,
            obj.affected,
            obj.blocking,
            obj.severity,
            obj.evidence,
            obj.artifact,
            obj.notes,
            obj.notesPreview,
            obj.references,
            obj.options,
            obj.freeResponse,
            obj.reason,
            obj.answeredAt,
            obj.optionsTotal,
            obj.archive,
            obj.resolution,
            obj.answer,
            obj.chosenOption,
            obj.answerer,
            obj.ancestorHistorical,
            obj.historical,
            obj.needsInput,
            obj.pendingDecision,
            obj.counts,
            obj.branchCounts,
            obj.ancestors,
            obj.ancestorsOmitted,
            obj.continuations,
            obj.flowStartEvent
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskDetail.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskDetail.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskDetail'
    public baboonTypeIdentifier() {
        return TaskDetail.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskDetail.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskDetail.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskDetail.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskDetail_JsonCodec {
        return TaskDetail_JsonCodec.instance
    }
    public static binCodec(): TaskDetail_UEBACodec {
        return TaskDetail_UEBACodec.instance
    }
}

export class TaskDetail_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskDetail): unknown {
        if (this !== TaskDetail_JsonCodec.lazyInstance.value) {
          return TaskDetail_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "project": value.project,
            "id": value.id,
            "parent": value.parent === undefined ? null : value.parent,
            "type": value.type_,
            "title": value.title,
            "tags": Array.from(value.tags),
            "status": value.status,
            "revision": value.revision.toString(),
            "archived": value.archived,
            "parentTitle": value.parentTitle === undefined ? null : value.parentTitle,
            "root": TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, value.root),
            "createdAt": value.createdAt === undefined ? null : value.createdAt,
            "updatedAt": value.updatedAt === undefined ? null : value.updatedAt,
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "origin": value.origin === undefined ? null : value.origin,
            "desc": value.desc === undefined ? null : value.desc,
            "requirements": value.requirements === undefined ? null : Array.from(value.requirements),
            "acceptance": value.acceptance === undefined ? null : value.acceptance,
            "next": value.next === undefined ? null : value.next,
            "position": value.position === undefined ? null : value.position,
            "assignee": value.assignee === undefined ? null : value.assignee,
            "disposition": value.disposition === undefined ? null : value.disposition,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
            "prUrl": value.prUrl === undefined ? null : value.prUrl,
            "findingKind": value.findingKind === undefined ? null : value.findingKind,
            "findingStatus": value.findingStatus === undefined ? null : value.findingStatus,
            "affected": value.affected === undefined ? null : value.affected,
            "blocking": value.blocking === undefined ? null : value.blocking,
            "severity": value.severity === undefined ? null : value.severity,
            "evidence": value.evidence === undefined ? null : value.evidence,
            "artifact": value.artifact === undefined ? null : Artifact_JsonCodec.instance.encode(BaboonCodecContext.Default, value.artifact),
            "notes": value.notes === undefined ? null : Array.from(value.notes).map(item => TaskNote_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "notesPreview": value.notesPreview === undefined ? null : NotePreview_JsonCodec.instance.encode(BaboonCodecContext.Default, value.notesPreview),
            "references": value.references === undefined ? null : Array.from(value.references),
            "options": value.options === undefined ? null : Array.from(value.options),
            "freeResponse": value.freeResponse === undefined ? null : value.freeResponse,
            "reason": value.reason === undefined ? null : value.reason,
            "answeredAt": value.answeredAt === undefined ? null : value.answeredAt,
            "optionsTotal": value.optionsTotal === undefined ? null : value.optionsTotal.toString(),
            "archive": value.archive === undefined ? null : ArchiveInfo_JsonCodec.instance.encode(BaboonCodecContext.Default, value.archive),
            "resolution": value.resolution === undefined ? null : value.resolution,
            "answer": value.answer === undefined ? null : value.answer,
            "chosenOption": value.chosenOption === undefined ? null : value.chosenOption.toString(),
            "answerer": value.answerer === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.answerer),
            "ancestorHistorical": value.ancestorHistorical === undefined ? null : value.ancestorHistorical,
            "historical": value.historical,
            "needsInput": value.needsInput,
            "pendingDecision": value.pendingDecision === undefined ? null : PendingDecision_JsonCodec.instance.encode(BaboonCodecContext.Default, value.pendingDecision),
            "counts": TaskCounts_JsonCodec.instance.encode(BaboonCodecContext.Default, value.counts),
            "branchCounts": BranchCounts_JsonCodec.instance.encode(BaboonCodecContext.Default, value.branchCounts),
            "ancestors": Array.from(value.ancestors).map(item => TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "ancestorsOmitted": value.ancestorsOmitted.toString(),
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "flowStartEvent": value.flowStartEvent === undefined ? null : value.flowStartEvent,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskDetail {
        if (this !== TaskDetail_JsonCodec .lazyInstance.value) {
            return TaskDetail_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskDetail (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["project"] as string,
            obj["id"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["type"] as string,
            obj["title"] as string,
            (obj["tags"] as unknown[]).map(item => item as string),
            obj["status"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["archived"] as boolean,
            obj["parentTitle"] === undefined || obj["parentTitle"] === null ? undefined : obj["parentTitle"] === undefined || obj["parentTitle"] === null ? undefined : obj["parentTitle"] as string,
            TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["root"]),
            obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] as string,
            obj["updatedAt"] === undefined || obj["updatedAt"] === null ? undefined : obj["updatedAt"] === undefined || obj["updatedAt"] === null ? undefined : obj["updatedAt"] as string,
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["origin"] === undefined || obj["origin"] === null ? undefined : obj["origin"] === undefined || obj["origin"] === null ? undefined : obj["origin"] as string,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["requirements"] === undefined || obj["requirements"] === null ? undefined : obj["requirements"] === undefined || obj["requirements"] === null ? undefined : (obj["requirements"] as unknown[]).map(item => item as string),
            obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["position"] === undefined || obj["position"] === null ? undefined : obj["position"] === undefined || obj["position"] === null ? undefined : obj["position"] as string,
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] as string,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
            obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : obj["prUrl"] as string,
            obj["findingKind"] === undefined || obj["findingKind"] === null ? undefined : obj["findingKind"] === undefined || obj["findingKind"] === null ? undefined : obj["findingKind"] as string,
            obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] as string,
            obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] as string,
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : Artifact_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["artifact"]),
            obj["notes"] === undefined || obj["notes"] === null ? undefined : obj["notes"] === undefined || obj["notes"] === null ? undefined : (obj["notes"] as unknown[]).map(item => TaskNote_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["notesPreview"] === undefined || obj["notesPreview"] === null ? undefined : obj["notesPreview"] === undefined || obj["notesPreview"] === null ? undefined : NotePreview_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["notesPreview"]),
            obj["references"] === undefined || obj["references"] === null ? undefined : obj["references"] === undefined || obj["references"] === null ? undefined : (obj["references"] as unknown[]).map(item => item as string),
            obj["options"] === undefined || obj["options"] === null ? undefined : obj["options"] === undefined || obj["options"] === null ? undefined : (obj["options"] as unknown[]).map(item => item as string),
            obj["freeResponse"] === undefined || obj["freeResponse"] === null ? undefined : obj["freeResponse"] === undefined || obj["freeResponse"] === null ? undefined : obj["freeResponse"] as boolean,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["answeredAt"] === undefined || obj["answeredAt"] === null ? undefined : obj["answeredAt"] === undefined || obj["answeredAt"] === null ? undefined : obj["answeredAt"] as string,
            obj["optionsTotal"] === undefined || obj["optionsTotal"] === null ? undefined : obj["optionsTotal"] === undefined || obj["optionsTotal"] === null ? undefined : BaboonInt64.read(obj["optionsTotal"], "i64/u64"),
            obj["archive"] === undefined || obj["archive"] === null ? undefined : obj["archive"] === undefined || obj["archive"] === null ? undefined : ArchiveInfo_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["archive"]),
            obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] as string,
            obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] as string,
            obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : BaboonInt64.read(obj["chosenOption"], "i64/u64"),
            obj["answerer"] === undefined || obj["answerer"] === null ? undefined : obj["answerer"] === undefined || obj["answerer"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["answerer"]),
            obj["ancestorHistorical"] === undefined || obj["ancestorHistorical"] === null ? undefined : obj["ancestorHistorical"] === undefined || obj["ancestorHistorical"] === null ? undefined : obj["ancestorHistorical"] as boolean,
            obj["historical"] as boolean,
            obj["needsInput"] as boolean,
            obj["pendingDecision"] === undefined || obj["pendingDecision"] === null ? undefined : obj["pendingDecision"] === undefined || obj["pendingDecision"] === null ? undefined : PendingDecision_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["pendingDecision"]),
            TaskCounts_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["counts"]),
            BranchCounts_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["branchCounts"]),
            (obj["ancestors"] as unknown[]).map(item => TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            BaboonInt64.read(obj["ancestorsOmitted"], "i64/u64"),
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["flowStartEvent"] === undefined || obj["flowStartEvent"] === null ? undefined : obj["flowStartEvent"] === undefined || obj["flowStartEvent"] === null ? undefined : obj["flowStartEvent"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskDetail_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskDetail_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskDetail'
    public baboonTypeIdentifier() {
        return TaskDetail_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskDetail_JsonCodec())
    public static get instance(): TaskDetail_JsonCodec {
        return TaskDetail_JsonCodec.lazyInstance.value
    }
}

export class TaskDetail_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskDetail, writer: BaboonBinWriter): void {
        if (this !== TaskDetail_UEBACodec.lazyInstance.value) {
            TaskDetail_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lens);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.verdict);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revisionReviewed);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(buffer, item);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parentTitle === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parentTitle);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                TaskRef_UEBACodec.instance.encode(ctx, value.root, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.createdAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.createdAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.updatedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.updatedAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.author === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.origin === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.origin);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.requirements === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.requirements).length);
                for (const item of value.requirements) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.acceptance === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.acceptance);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.next);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.position === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.position);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.assignee);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.workingRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.workingRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.prUrl === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.prUrl);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.findingKind === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingKind);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.findingStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingStatus);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.affected === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.affected);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.severity);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.evidence === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.evidence);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Artifact_UEBACodec.instance.encode(ctx, value.artifact, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.notes === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.notes).length);
                for (const item of value.notes) {
                    TaskNote_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.notesPreview === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                NotePreview_UEBACodec.instance.encode(ctx, value.notesPreview, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.references === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.references).length);
                for (const item of value.references) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.options === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(buffer, item);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.freeResponse === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.freeResponse);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answeredAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answeredAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.optionsTotal === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.optionsTotal);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.archive === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                ArchiveInfo_UEBACodec.instance.encode(ctx, value.archive, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.resolution === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.resolution);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.chosenOption === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.chosenOption);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answerer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.ancestorHistorical === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.ancestorHistorical);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.historical);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.needsInput);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.pendingDecision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                PendingDecision_UEBACodec.instance.encode(ctx, value.pendingDecision, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                TaskCounts_UEBACodec.instance.encode(ctx, value.counts, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 65)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BranchCounts_UEBACodec.instance.encode(ctx, value.branchCounts, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 33)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.ancestors).length);
            for (const item of value.ancestors) {
                TaskRef_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.ancestorsOmitted);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.continuations === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flowStartEvent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.flowStartEvent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lens);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.verdict);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revisionReviewed);
            }
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.id);
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeI32(writer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(writer, item);
            }
            BinTools.writeString(writer, value.status);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeBool(writer, value.archived);
            if (value.parentTitle === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parentTitle);
            }
            TaskRef_UEBACodec.instance.encode(ctx, value.root, writer);
            if (value.createdAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.createdAt);
            }
            if (value.updatedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.updatedAt);
            }
            if (value.author === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, writer);
            }
            if (value.origin === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.origin);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.requirements === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.requirements).length);
                for (const item of value.requirements) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.acceptance === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.acceptance);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.position === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.position);
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.assignee);
            }
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
            if (value.prUrl === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.prUrl);
            }
            if (value.findingKind === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingKind);
            }
            if (value.findingStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingStatus);
            }
            if (value.affected === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.affected);
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Artifact_UEBACodec.instance.encode(ctx, value.artifact, writer);
            }
            if (value.notes === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.notes).length);
                for (const item of value.notes) {
                    TaskNote_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.notesPreview === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                NotePreview_UEBACodec.instance.encode(ctx, value.notesPreview, writer);
            }
            if (value.references === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.references).length);
                for (const item of value.references) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.options === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.freeResponse === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.freeResponse);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.answeredAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answeredAt);
            }
            if (value.optionsTotal === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.optionsTotal);
            }
            if (value.archive === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                ArchiveInfo_UEBACodec.instance.encode(ctx, value.archive, writer);
            }
            if (value.resolution === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.resolution);
            }
            if (value.answer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answer);
            }
            if (value.chosenOption === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.chosenOption);
            }
            if (value.answerer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, writer);
            }
            if (value.ancestorHistorical === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.ancestorHistorical);
            }
            BinTools.writeBool(writer, value.historical);
            BinTools.writeBool(writer, value.needsInput);
            if (value.pendingDecision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                PendingDecision_UEBACodec.instance.encode(ctx, value.pendingDecision, writer);
            }
            TaskCounts_UEBACodec.instance.encode(ctx, value.counts, writer);
            BranchCounts_UEBACodec.instance.encode(ctx, value.branchCounts, writer);
            BinTools.writeI32(writer, Array.from(value.ancestors).length);
            for (const item of value.ancestors) {
                TaskRef_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI64(writer, value.ancestorsOmitted);
            if (value.continuations === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.flowStartEvent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowStartEvent);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskDetail {
        if (this !== TaskDetail_UEBACodec .lazyInstance.value) {
            return TaskDetail_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 50);
        if (ctx.useIndices && indexCount !== 50) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const project = BinTools.readString(reader);
        const id = BinTools.readString(reader);
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const tags = Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader));
        const status = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const archived = BinTools.readBool(reader);
        const parentTitle = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const root = TaskRef_UEBACodec.instance.decode(ctx, reader);
        const createdAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const updatedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const origin = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const requirements = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const acceptance = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const position = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const prUrl = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const findingKind = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const findingStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const affected = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : Artifact_UEBACodec.instance.decode(ctx, reader));
        const notes = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => TaskNote_UEBACodec.instance.decode(ctx, reader)));
        const notesPreview = (BinTools.readByte(reader) === 0 ? undefined : NotePreview_UEBACodec.instance.decode(ctx, reader));
        const references = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const options = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const freeResponse = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answeredAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const optionsTotal = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const archive = (BinTools.readByte(reader) === 0 ? undefined : ArchiveInfo_UEBACodec.instance.decode(ctx, reader));
        const resolution = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answer = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const chosenOption = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const answerer = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const ancestorHistorical = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const historical = BinTools.readBool(reader);
        const needsInput = BinTools.readBool(reader);
        const pendingDecision = (BinTools.readByte(reader) === 0 ? undefined : PendingDecision_UEBACodec.instance.decode(ctx, reader));
        const counts = TaskCounts_UEBACodec.instance.decode(ctx, reader);
        const branchCounts = BranchCounts_UEBACodec.instance.decode(ctx, reader);
        const ancestors = Array.from({ length: BinTools.readI32(reader) }, () => TaskRef_UEBACodec.instance.decode(ctx, reader));
        const ancestorsOmitted = BinTools.readI64(reader);
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        const flowStartEvent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new TaskDetail(
            lens,
            verdict,
            revisionReviewed,
            project,
            id,
            parent,
            type_,
            title,
            tags,
            status,
            revision,
            archived,
            parentTitle,
            root,
            createdAt,
            updatedAt,
            author,
            origin,
            desc,
            requirements,
            acceptance,
            next,
            position,
            assignee,
            disposition,
            workingRevision,
            prUrl,
            findingKind,
            findingStatus,
            affected,
            blocking,
            severity,
            evidence,
            artifact,
            notes,
            notesPreview,
            references,
            options,
            freeResponse,
            reason,
            answeredAt,
            optionsTotal,
            archive,
            resolution,
            answer,
            chosenOption,
            answerer,
            ancestorHistorical,
            historical,
            needsInput,
            pendingDecision,
            counts,
            branchCounts,
            ancestors,
            ancestorsOmitted,
            continuations,
            flowStartEvent,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskDetail_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskDetail_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskDetail'
    public baboonTypeIdentifier() {
        return TaskDetail_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskDetail_UEBACodec())
    public static get instance(): TaskDetail_UEBACodec {
        return TaskDetail_UEBACodec.lazyInstance.value
    }
}